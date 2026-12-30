//! The window: input, layout and drawing for one session.
use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::{Duration, Instant};

use alacritty_terminal::event::{Event as TermEvent, EventListener, WindowSize};
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::{Column, Line, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::{RenderableCursor, TermMode};
use alacritty_terminal::vte::ansi::{CursorShape, Rgb};
use arboard::Clipboard;
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, Ime, KeyEvent, MouseButton, MouseScrollDelta, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoopProxy};
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};
use winit::window::{Window, WindowId};

use crate::canvas::Canvas;
use crate::crop::{bottom_below_cursor, first_visible_row, measure_rows};
use crate::font::Fonts;
use crate::options::Options;
use crate::session::{Session, Size};
use crate::{keys, theme};

const TITLE: &str = "tweakterm (native)";
const COLS: usize = 120;
const ROWS: usize = 34;
const PADDING: f64 = 8.0;
const SETTLE: Duration = Duration::from_millis(150);
const DOUBLE_CLICK: Duration = Duration::from_millis(400);

#[derive(Clone)]
pub struct Proxy(EventLoopProxy<TermEvent>);

impl EventListener for Proxy {
    fn send_event(&self, event: TermEvent) {
        // Fails only while the app is closing.
        let _ = self.0.send_event(event);
    }
}

struct View {
    window: Rc<Window>,
    surface: softbuffer::Surface<Rc<Window>, Rc<Window>>,
    fonts: Fonts,
    session: Session<Proxy>,
    visible: usize,
}

pub struct App {
    options: Options,
    proxy: EventLoopProxy<TermEvent>,
    view: Option<View>,
    pub failure: Option<String>,
    clipboard: Option<Clipboard>,
    modifiers: ModifiersState,
    preedit: String,
    /// Ctrl key combination that is down, so that an IME passing it on again does not send it twice.
    held: Option<KeyCode>,
    mouse: PhysicalPosition<f64>,
    selecting: bool,
    last_click: Option<(Instant, Point)>,
    wheel: f64,
    hiding: bool,
    /// Rows hidden at the bottom right now; fewer than asked for while the cursor is in them.
    bottom: usize,
    revealed_row: Option<usize>,
    cursor_state: Option<(usize, i32, usize, bool)>,
    settle_at: Option<Instant>,
}

impl App {
    pub fn new(options: Options, proxy: EventLoopProxy<TermEvent>) -> Self {
        Self {
            bottom: options.hide_bottom,
            options,
            proxy,
            view: None,
            failure: None,
            clipboard: Clipboard::new().ok(),
            modifiers: ModifiersState::empty(),
            preedit: String::new(),
            held: None,
            mouse: PhysicalPosition::default(),
            selecting: false,
            last_click: None,
            wheel: 0.0,
            hiding: true,
            revealed_row: None,
            cursor_state: None,
            settle_at: None,
        }
    }

    fn open(&mut self, event_loop: &ActiveEventLoop) -> Result<View, Box<dyn std::error::Error>> {
        let window =
            Rc::new(event_loop.create_window(Window::default_attributes().with_title(TITLE).with_visible(false))?);
        let scale = window.scale_factor();
        let fonts = Fonts::new(self.options.font_size * scale as f32);
        let padding = (2.0 * PADDING * scale).round() as u32;
        let _ = window.request_inner_size(PhysicalSize::new(
            (COLS * fonts.cell_width) as u32 + padding,
            (ROWS * fonts.cell_height) as u32 + padding,
        ));
        window.set_ime_allowed(true);
        let context = softbuffer::Context::new(window.clone())?;
        let surface = softbuffer::Surface::new(&context, window.clone())?;
        let (hide_top, hide_bottom) = self.hidden();
        let (size, visible) = grid(window.inner_size(), scale, &fonts, hide_top, hide_bottom);
        let cell = (fonts.cell_width, fonts.cell_height);
        let command = &self.options.command;
        let session = Session::start(command, self.options.cwd.clone(), size, cell, Proxy(self.proxy.clone()))
            .map_err(|error| format!("could not start {}: {error}", command[0]))?;
        window.set_visible(true);
        Ok(View { window, surface, fonts, session, visible })
    }

    fn hidden(&self) -> (usize, usize) {
        if self.hiding { (self.options.hide_top, self.options.hide_bottom) } else { (0, 0) }
    }

    fn layout(&mut self) {
        let hide_top = self.hidden().0;
        let Some(view) = &mut self.view else { return };
        let pixels = view.window.inner_size();
        if pixels.width == 0 || pixels.height == 0 {
            return;
        }
        let (size, visible) = grid(pixels, view.window.scale_factor(), &view.fonts, hide_top, self.bottom);
        view.visible = visible;
        view.session.resize(size, (view.fonts.cell_width, view.fonts.cell_height));
        view.window.request_redraw();
    }

    fn toggle_hiding(&mut self) {
        self.hiding = !self.hiding;
        self.bottom = self.hidden().1;
        self.revealed_row = None;
        self.cursor_state = None;
        self.layout();
        self.watch_cursor();
    }

    /// Programs move the cursor around while repainting; only react once it has stayed in place.
    fn watch_cursor(&mut self) {
        let Some(view) = &self.view else { return };
        let term = view.session.term.lock();
        let shown = term.mode().contains(TermMode::SHOW_CURSOR);
        let state = (term.screen_lines(), term.grid().cursor.point.line.0, term.grid().display_offset(), shown);
        if self.cursor_state != Some(state) {
            self.cursor_state = Some(state);
            self.settle_at = Some(Instant::now() + SETTLE);
        }
    }

    fn keep_cursor_visible(&mut self) {
        self.settle_at = None;
        let Some((rows, line, offset, shown)) = self.cursor_state else { return };
        self.revealed_row = (shown && offset == 0).then_some(line.max(0) as usize);
        if let Some(row) = self.revealed_row {
            let bottom = bottom_below_cursor(self.hidden().1, rows, row);
            if bottom != self.bottom {
                self.bottom = bottom;
                self.layout();
            }
        }
        self.redraw();
    }

    fn redraw(&self) {
        if let Some(view) = &self.view {
            view.window.request_redraw();
        }
    }

    fn first_row(&self, offset: usize, history: usize) -> usize {
        let revealed = if offset == 0 { self.revealed_row } else { None };
        first_visible_row(self.hidden().0, revealed, history > 0 && offset == history)
    }

    fn send(&self, bytes: Vec<u8>) {
        let Some(view) = &self.view else { return };
        let mut term = view.session.term.lock();
        term.scroll_display(Scroll::Bottom);
        term.selection = None;
        drop(term);
        view.session.write(bytes);
        view.window.request_redraw();
    }

    fn has_selection(&self) -> bool {
        self.view.as_ref().is_some_and(|view| {
            view.session.term.lock().selection.as_ref().is_some_and(|selection| !selection.is_empty())
        })
    }

    fn copy(&mut self) {
        let Some(view) = &self.view else { return };
        let mut term = view.session.term.lock();
        if let (Some(text), Some(clipboard)) = (term.selection_to_string(), &mut self.clipboard)
            && !text.is_empty()
        {
            let _ = clipboard.set_text(text);
        }
        term.selection = None;
        view.window.request_redraw();
    }

    fn paste(&mut self) {
        let Some(text) = self.clipboard.as_mut().and_then(|clipboard| clipboard.get_text().ok()) else { return };
        let Some(view) = &self.view else { return };
        let bracketed = view.session.term.lock().mode().contains(TermMode::BRACKETED_PASTE);
        self.send(keys::paste(&text, bracketed));
    }

    fn key(&mut self, event: KeyEvent) {
        let code = match event.physical_key {
            PhysicalKey::Code(code) => Some(code),
            PhysicalKey::Unidentified(_) => None,
        };
        if event.state == ElementState::Released {
            if code == self.held {
                self.held = None;
            }
            return;
        }
        let mods = self.modifiers;
        if mods.control_key() && !mods.alt_key() {
            if code.is_some() && code == self.held && !event.repeat {
                return;
            }
            self.held = code;
            match (code, mods.shift_key()) {
                (Some(KeyCode::KeyH), true) => return self.toggle_hiding(),
                (Some(KeyCode::KeyC), true) => return self.copy(),
                (Some(KeyCode::KeyC), false) if self.has_selection() => return self.copy(),
                (Some(KeyCode::KeyV), _) => return self.paste(),
                _ => (),
            }
        }
        if mods.shift_key()
            && let Key::Named(NamedKey::PageUp | NamedKey::PageDown) = event.logical_key
        {
            let up = event.logical_key == Key::Named(NamedKey::PageUp);
            return self.scroll(if up { Scroll::PageUp } else { Scroll::PageDown });
        }
        let Some(view) = &self.view else { return };
        let app_cursor = view.session.term.lock().mode().contains(TermMode::APP_CURSOR);
        if let Some(bytes) = keys::encode(&event.logical_key, code, event.text.as_deref(), mods, app_cursor) {
            self.send(bytes);
        }
    }

    fn scroll(&mut self, scroll: Scroll) {
        if let Some(view) = &self.view {
            view.session.term.lock().scroll_display(scroll);
        }
        self.watch_cursor();
        self.redraw();
    }

    fn wheel(&mut self, delta: MouseScrollDelta) {
        let Some(view) = &self.view else { return };
        self.wheel += match delta {
            MouseScrollDelta::LineDelta(_, y) => y as f64 * 3.0,
            MouseScrollDelta::PixelDelta(position) => position.y / view.fonts.cell_height as f64,
        };
        let lines = self.wheel.trunc() as i32;
        self.wheel -= lines as f64;
        if lines == 0 {
            return;
        }
        let mode = *view.session.term.lock().mode();
        let count = lines.unsigned_abs() as usize;
        if mode.intersects(TermMode::MOUSE_MODE) && mode.contains(TermMode::SGR_MOUSE) && !self.modifiers.shift_key() {
            let (point, _) = self.point_at_mouse();
            let button = if lines > 0 { 64 } else { 65 };
            let report = format!("\x1b[<{button};{};{}M", point.column.0 + 1, point.line.0.max(0) + 1);
            // One report per notch, as programs scroll several lines for each.
            view.session.write(report.repeat(count.div_ceil(3)).into_bytes());
        } else if mode.contains(TermMode::ALT_SCREEN | TermMode::ALTERNATE_SCROLL) {
            let arrow = if lines > 0 { "\x1bOA" } else { "\x1bOB" };
            view.session.write(arrow.repeat(count).into_bytes());
        } else {
            self.scroll(Scroll::Delta(lines));
        }
    }

    /// The cell under the mouse in the terminal grid, and the half of it the mouse is in.
    fn point_at_mouse(&self) -> (Point, Side) {
        let Some(view) = &self.view else { return (Point::default(), Side::Left) };
        let (left, top) = origin(view);
        let x = (self.mouse.x - left as f64).max(0.0) / view.fonts.cell_width as f64;
        let y = (self.mouse.y - top as f64).max(0.0) / view.fonts.cell_height as f64;
        let term = view.session.term.lock();
        let offset = term.grid().display_offset();
        let row = (y as usize).min(view.visible - 1) + self.first_row(offset, term.history_size());
        let column = Column((x as usize).min(term.columns() - 1));
        let side = if x.fract() < 0.5 && (x as usize) < term.columns() { Side::Left } else { Side::Right };
        (Point::new(Line(row.min(term.screen_lines() - 1) as i32 - offset as i32), column), side)
    }

    fn press(&mut self) {
        let (point, side) = self.point_at_mouse();
        let double = self.last_click.is_some_and(|(at, last)| last == point && at.elapsed() < DOUBLE_CLICK);
        self.last_click = Some((Instant::now(), point));
        let kind = if double { SelectionType::Semantic } else { SelectionType::Simple };
        if let Some(view) = &self.view {
            view.session.term.lock().selection = Some(Selection::new(kind, point, side));
        }
        self.selecting = true;
        self.redraw();
    }

    fn drag(&mut self) {
        let (point, side) = self.point_at_mouse();
        if let Some(view) = &self.view
            && let Some(selection) = &mut view.session.term.lock().selection
        {
            selection.update(point, side);
        }
        self.redraw();
    }

    fn draw(&mut self) -> Result<(), softbuffer::SoftBufferError> {
        let Some(view) = &self.view else { return Ok(()) };
        let size = view.window.inner_size();
        let (Some(width), Some(height)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return Ok(());
        };
        let (left, top) = origin(view);
        let first = {
            let term = view.session.term.lock();
            self.first_row(term.grid().display_offset(), term.history_size())
        };
        let Some(View { window, surface, fonts, session, visible }) = &mut self.view else { return Ok(()) };
        surface.resize(width, height)?;
        let mut buffer = surface.buffer_mut()?;
        let mut canvas = Canvas { pixels: &mut buffer, width: size.width as usize, height: size.height as usize };
        canvas.pixels.fill(theme::BACKGROUND);
        let (cell_width, cell_height) = (fonts.cell_width, fonts.cell_height);

        let term = session.term.lock();
        let columns = term.columns();
        let content = term.renderable_content();
        let place = |point: Point| {
            let row = (point.line.0 + content.display_offset as i32 - first as i32) as usize;
            (row < *visible).then_some((left + point.column.0 * cell_width, top + row * cell_height))
        };
        let RenderableCursor { shape, point: cursor } = content.cursor;
        let cursor_at = (shape != CursorShape::Hidden).then(|| place(cursor)).flatten();
        for cell in content.display_iter {
            let Some((x, y)) = place(cell.point) else { continue };
            if cell.flags.intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER) {
                continue;
            }
            let mut foreground = theme::resolve(cell.fg, content.colors);
            let mut background = theme::resolve(cell.bg, content.colors);
            if cell.flags.contains(Flags::INVERSE) {
                std::mem::swap(&mut foreground, &mut background);
            }
            if cell.flags.contains(Flags::DIM) {
                foreground = theme::blend(background, foreground, 160);
            }
            if content.selection.is_some_and(|range| range.contains(cell.point)) {
                background = theme::SELECTION;
            }
            let wide = cell_width * if cell.flags.contains(Flags::WIDE_CHAR) { 2 } else { 1 };
            if background != theme::BACKGROUND {
                canvas.rect(x, y, wide, cell_height, background);
            }
            if cell.flags.contains(Flags::HIDDEN) {
                continue;
            }
            let bold = cell.flags.contains(Flags::BOLD);
            canvas.character(fonts, x, y, cell.c, bold, foreground);
            for mark in cell.zerowidth().unwrap_or_default() {
                canvas.character(fonts, x, y, *mark, bold, foreground);
            }
            let line = (cell_height / 16).max(1);
            if cell.flags.intersects(Flags::ALL_UNDERLINES) {
                canvas.rect(x, y + fonts.baseline as usize + line, wide, line, foreground);
            }
            if cell.flags.contains(Flags::STRIKEOUT) {
                canvas.rect(x, y + cell_height / 2, wide, line, foreground);
            }
        }

        // Hidden cursors still tell where the text being composed belongs.
        if let Some((mut x, y)) = place(cursor) {
            window.set_ime_cursor_area(
                PhysicalPosition::new(x as i32, y as i32),
                PhysicalSize::new(cell_width as u32, cell_height as u32),
            );
            let line = (cell_height / 12).max(2);
            for character in self.preedit.chars() {
                let wide = cell_width * if character.is_ascii() { 1 } else { 2 };
                x = x.min(left + (columns * cell_width).saturating_sub(wide));
                canvas.rect(x, y, wide, cell_height, theme::SELECTION);
                canvas.character(fonts, x, y, character, false, theme::FOREGROUND);
                canvas.rect(x, y + cell_height - line, wide, line, theme::CURSOR);
                x += wide;
            }
            if cursor_at.is_some() && self.preedit.is_empty() {
                canvas.rect(x, y, line, cell_height, theme::CURSOR);
            }
        }
        drop(term);
        window.pre_present_notify();
        buffer.present()
    }
}

fn padding(scale: f64) -> usize {
    (PADDING * scale).round() as usize
}

fn grid(size: PhysicalSize<u32>, scale: f64, fonts: &Fonts, hide_top: usize, hide_bottom: usize) -> (Size, usize) {
    let inside = |length: u32| (length as usize).saturating_sub(2 * padding(scale));
    let rows = measure_rows(inside(size.height), fonts.cell_height, hide_top, hide_bottom);
    let cols = (inside(size.width) / fonts.cell_width).max(2);
    (Size { cols, rows: rows.total }, rows.visible)
}

/// Cells rarely fill the window exactly; split the rest evenly between the sides.
fn origin(view: &View) -> (usize, usize) {
    let size = view.window.inner_size();
    let center = |length: u32, used: usize| (length as usize).saturating_sub(used) / 2;
    (
        center(size.width, view.session.size().cols * view.fonts.cell_width),
        center(size.height, view.visible * view.fonts.cell_height),
    )
}

impl ApplicationHandler<TermEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.view.is_some() {
            return;
        }
        match self.open(event_loop) {
            Ok(view) => {
                self.view = Some(view);
                self.layout();
            }
            Err(error) => {
                self.failure = Some(error.to_string());
                event_loop.exit();
            }
        }
    }

    fn new_events(&mut self, _event_loop: &ActiveEventLoop, _cause: StartCause) {
        if self.settle_at.is_some_and(|at| at <= Instant::now()) {
            self.keep_cursor_visible();
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        event_loop.set_control_flow(self.settle_at.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: TermEvent) {
        let Some(view) = &self.view else { return };
        match event {
            TermEvent::Wakeup => {
                self.watch_cursor();
                self.redraw();
            }
            TermEvent::PtyWrite(text) => view.session.write(text.into_bytes()),
            TermEvent::Title(title) => view.window.set_title(&format!("{title} - {TITLE}")),
            TermEvent::ResetTitle => view.window.set_title(TITLE),
            TermEvent::ClipboardStore(_, text) => {
                if let Some(clipboard) = &mut self.clipboard {
                    let _ = clipboard.set_text(text);
                }
            }
            TermEvent::ColorRequest(index, format) => {
                let color = view.session.term.lock().colors()[index].unwrap_or_else(|| {
                    let [_, r, g, b] = theme::palette(index).to_be_bytes();
                    Rgb { r, g, b }
                });
                view.session.write(format(color).into_bytes());
            }
            TermEvent::TextAreaSizeRequest(format) => {
                let size = view.session.size();
                let reply = format(WindowSize {
                    num_lines: size.rows as u16,
                    num_cols: size.cols as u16,
                    cell_width: view.fonts.cell_width as u16,
                    cell_height: view.fonts.cell_height as u16,
                });
                view.session.write(reply.into_bytes());
            }
            TermEvent::Exit | TermEvent::ChildExit(_) => event_loop.exit(),
            _ => (),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.draw() {
                    self.failure = Some(format!("could not draw: {error}"));
                    event_loop.exit();
                }
            }
            WindowEvent::Resized(_) => self.layout(),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                if let Some(view) = &mut self.view {
                    view.fonts = Fonts::new(self.options.font_size * scale_factor as f32);
                }
                self.layout();
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::Focused(false) => self.held = None,
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } => self.key(event),
            WindowEvent::Ime(Ime::Preedit(text, _)) => {
                self.preedit = text;
                self.redraw();
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                self.preedit.clear();
                self.send(text.into_bytes());
            }
            WindowEvent::Ime(Ime::Disabled) => {
                self.preedit.clear();
                self.redraw();
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.mouse = position;
                if self.selecting {
                    self.drag();
                }
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => match state {
                ElementState::Pressed => self.press(),
                ElementState::Released => self.selecting = false,
            },
            WindowEvent::MouseWheel { delta, .. } => self.wheel(delta),
            _ => (),
        }
    }
}
