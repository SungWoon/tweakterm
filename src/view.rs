//! The window: its tabs, and what mouse and keyboard do to them.
use std::fs::{File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use alacritty_terminal::event::{Event as TermEvent, WindowSize};
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::{Column, Line, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::TermMode;
use alacritty_terminal::vte::ansi::Rgb;
use arboard::Clipboard;
use serde_json::{Value, json};
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, Ime, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};
use winit::platform::windows::{IconExtWindows, WindowAttributesExtWindows};
use winit::window::{CursorIcon, Icon, UserAttentionType, Window};

use crate::config::{Appearance, Config, KeyPath, Launch, Settings, default_shell};
use crate::crop::measure_rows;
use crate::font::{Fonts, is_available};
use crate::input::TextInput;
use crate::keys::{self, Shortcut, shortcut_text};
use crate::language::{self, tr};
use crate::lines::{logical_line, search};
use crate::links;
use crate::options::Options;
use crate::picture::{Background, Icons};
use crate::place::{Area, Spot, place, spot, spot_of};
use crate::session::Size;
use crate::settings::{Action, FileKind, Frame, Panel, Part};
use crate::strip::{Hit, Rect, Strip};
use crate::tab::{AppEvent, Tab};
use crate::tabs::{self, SavedTab, SavedWindow};
use crate::win32;

const TITLE: &str = "tweakterm";
/// The number that build.rs gives the icon in the program file.
const ICON: u16 = 1;
const UI_FONT_SIZE: f32 = 12.0;
const DOUBLE_CLICK: Duration = Duration::from_millis(400);
const BLINK: Duration = Duration::from_millis(530);
const TOAST: Duration = Duration::from_secs(8);
const DRAG_THRESHOLD: f64 = 5.0;
const PANEL_WIDTH: f64 = 520.0;

pub struct Drag {
    pub id: u64,
    pub moving: bool,
    start: f64,
}

/// Text under the mouse that can be opened while Ctrl is held.
pub struct Link {
    pub cells: Vec<Point>,
    target: String,
}

pub struct Search {
    pub input: TextInput,
    pub focused: bool,
    pub found: Vec<(Point, Point)>,
    pub current: usize,
}

pub struct View {
    pub window: Rc<Window>,
    pub surface: softbuffer::Surface<Rc<Window>, Rc<Window>>,
    pub fonts: Fonts,
    pub ui_fonts: Fonts,
    pub background: Background,
    pub icons: Icons,
    pub tabs: Vec<Tab>,
    pub active: usize,
    pub profiles: Vec<String>,
    /// How each of the profiles is started, for their icons.
    pub launches: Vec<Launch>,
    pub hover: Hit,
    pub drag: Option<Drag>,
    /// The new name of the active tab while it is being typed.
    pub renaming: Option<TextInput>,
    pub search: Option<Search>,
    pub link: Option<Link>,
    /// The settings screen, while it is open.
    pub panel: Option<Panel>,
    pub preedit: String,
    pub toast: Option<(String, Instant)>,
    pub blink_on: bool,
    pub focused: bool,
    /// The last tab is gone or the window was asked to close.
    pub done: bool,
    config: Config,
    config_option: Option<PathBuf>,
    proxy: EventLoopProxy<AppEvent>,
    font_key: (String, f32, f32, f64),
    shortcuts: Vec<(Shortcut, String)>,
    /// Where the tabs are remembered; only the first running copy of the app does so.
    session_file: Option<(PathBuf, File)>,
    saved: Option<SavedWindow>,
    start_cwd: String,
    next_id: u64,
    closing: Vec<JoinHandle<()>>,
    clipboard: Option<Clipboard>,
    modifiers: ModifiersState,
    /// Ctrl key combination that is down, so that an IME passing it on again does not run it twice.
    held: Option<KeyCode>,
    mouse: PhysicalPosition<f64>,
    /// Output has arrived since the last search. Searching once per frame keeps up with any amount of it.
    search_stale: bool,
    selecting: bool,
    /// Mouse button that is down in a program that asked for the mouse.
    forwarded: Option<u8>,
    last_reported: Point,
    last_press: Option<(Instant, Hit, PhysicalPosition<f64>)>,
    wheel: f64,
    menu_open: bool,
    title_bar_override: Option<bool>,
    next_blink: Instant,
}

fn font_key(appearance: &Appearance, scale: f64) -> (String, f32, f32, f64) {
    (appearance.font_family.clone(), appearance.font_size, appearance.line_height, scale)
}

fn build_fonts((family, size, line_height, scale): &(String, f32, f32, f64)) -> Fonts {
    Fonts::new(family, *size, *scale as f32, *line_height)
}

fn ui_fonts(scale: f64) -> Fonts {
    Fonts::interface(UI_FONT_SIZE, scale as f32)
}

/// Held open for as long as the app runs; a second copy cannot open it.
fn claim_session(config: &Config) -> Option<(PathBuf, File)> {
    let folder = config.file.parent()?;
    let mut options = OpenOptions::new();
    let lock = options.write(true).create(true).truncate(true).share_mode(0).open(folder.join("native.lock")).ok()?;
    Some((folder.join("session-native.json"), lock))
}

fn launches(config: &Config) -> Vec<Launch> {
    config.profiles().iter().map(|name| config.resolve(Some(name)).launch).collect()
}

fn file_target(file: &Path, line: u32, column: u32) -> String {
    if file.is_dir() {
        // The trailing separator makes sure that Windows treats the target as a folder.
        format!("{}\\", file.display())
    } else {
        links::editor_address(file, line, column)
    }
}

/// Addresses set by programs may use any protocol; only harmless ones are opened.
fn address_target(address: &str) -> Option<String> {
    let scheme = address.split_once(':')?.0.to_ascii_lowercase();
    match scheme.as_str() {
        "http" | "https" | "mailto" => Some(address.into()),
        "file" => {
            let path = links::path_of_file_address(address)?;
            links::existing_file("", &path).map(|file| file_target(&file, 0, 0))
        }
        _ => None,
    }
}

impl View {
    pub fn open(
        event_loop: &ActiveEventLoop,
        options: Options,
        config: Config,
        proxy: EventLoopProxy<AppEvent>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let settings = config.resolve(options.profile.as_deref());
        let attributes = Window::default_attributes()
            .with_title(TITLE)
            .with_window_icon(Icon::from_resource(ICON, None).ok())
            .with_taskbar_icon(Icon::from_resource(ICON, None).ok())
            .with_visible(false)
            .with_decorations(false)
            .with_undecorated_shadow(true)
            .with_min_inner_size(PhysicalSize::new(300, 120));
        let window = Rc::new(event_loop.create_window(attributes)?);
        window.set_ime_allowed(true);
        let scale = window.scale_factor();
        let font_key = font_key(&settings.appearance, scale);
        let context = softbuffer::Context::new(window.clone())?;

        let asks_for_tab = options.asks_for_tab();
        let start = options.cwd.or(options.default_cwd).map_or_else(std::env::current_dir, std::path::absolute)?;
        // cmd files pass "folder\." because a quote after a backslash would be taken literally.
        let start_cwd = start.components().collect::<PathBuf>().to_string_lossy().into_owned();
        let session_file = claim_session(&config);
        let wanted = SavedTab { profile: settings.profile.clone(), name: String::new(), cwd: start_cwd.clone() };
        let restored = session_file
            .as_ref()
            .filter(|_| settings.restore_tabs)
            .and_then(|(file, _)| tabs::load(file, &config.profiles()));
        let first = match restored {
            Some(saved) if asks_for_tab => tabs::with_requested(saved, wanted),
            Some(saved) => saved,
            None => SavedWindow { tabs: vec![wanted], active: 0 },
        };

        let mut view = Self {
            surface: softbuffer::Surface::new(&context, window.clone())?,
            fonts: build_fonts(&font_key),
            ui_fonts: ui_fonts(scale),
            background: Background::default(),
            icons: Icons::default(),
            window,
            tabs: Vec::new(),
            active: 0,
            profiles: config.profiles(),
            launches: launches(&config),
            hover: Hit::Terminal,
            drag: None,
            renaming: None,
            search: None,
            link: None,
            panel: None,
            preedit: String::new(),
            toast: None,
            blink_on: true,
            focused: true,
            done: false,
            config,
            config_option: options.config,
            proxy,
            font_key,
            shortcuts: Vec::new(),
            session_file,
            saved: None,
            start_cwd,
            next_id: 0,
            closing: Vec::new(),
            clipboard: Clipboard::new().ok(),
            modifiers: ModifiersState::empty(),
            held: None,
            mouse: PhysicalPosition::default(),
            search_stale: false,
            selecting: false,
            forwarded: None,
            last_reported: Point::default(),
            last_press: None,
            wheel: 0.0,
            menu_open: false,
            title_bar_override: None,
            next_blink: Instant::now() + BLINK,
        };
        view.fit_window(&settings);
        for tab in first.tabs {
            view.add_tab(tab);
        }
        view.activate(first.active);
        view.window.set_visible(true);
        view.apply_window_style();
        Ok(view)
    }

    /// Ends every program and waits until they are gone.
    pub fn close(mut self) {
        self.save_session();
        self.window.set_visible(false);
        for tab in std::mem::take(&mut self.tabs) {
            self.closing.push(std::thread::spawn(move || drop(tab.session)));
        }
        for thread in self.closing.drain(..) {
            let _ = thread.join();
        }
    }

    // Layout

    fn settings(&self) -> &Settings {
        &self.tabs[self.active].settings
    }

    fn title_bar_shown(&self) -> bool {
        self.title_bar_override
            .unwrap_or_else(|| self.tabs.get(self.active).is_none_or(|tab| tab.settings.appearance.title_bar))
    }

    pub fn strip(&self) -> Strip {
        let size = self.window.inner_size();
        Strip {
            scale: self.window.scale_factor(),
            width: size.width as f64,
            window_height: size.height as f64,
            tabs: self.tabs.len(),
            shown: self.title_bar_shown(),
            padding: self.tabs.get(self.active).map_or(0.0, |tab| tab.settings.appearance.padding),
            maximized: self.window.is_maximized(),
            menu: self.menu_open.then_some(self.profiles.len()),
            searching: self.search.is_some(),
        }
    }

    /// Room for the terminal, without the title bar and the padding.
    fn stage(&self, appearance: &Appearance) -> (usize, usize) {
        let size = self.window.inner_size();
        let padding = 2 * (appearance.padding * self.window.scale_factor()).round() as usize;
        let bar = self.strip().height() as usize;
        ((size.width as usize).saturating_sub(padding), (size.height as usize).saturating_sub(padding + bar))
    }

    fn grid(&self, appearance: &Appearance, (hide_top, hide_bottom): (usize, usize)) -> (Size, usize) {
        let (width, height) = self.stage(appearance);
        let rows = measure_rows(height, self.fonts.cell_height, hide_top, hide_bottom);
        (Size { cols: (width / self.fonts.cell_width).max(2), rows: rows.total }, rows.visible)
    }

    /// Cells rarely fill the window exactly; split the rest evenly between the sides.
    pub fn origin(&self) -> (usize, usize) {
        let Some(tab) = self.tabs.get(self.active) else { return (0, 0) };
        let (width, height) = self.stage(&tab.settings.appearance);
        let padding = (tab.settings.appearance.padding * self.window.scale_factor()).round() as usize;
        let used = (tab.session.size().cols * self.fonts.cell_width, tab.visible * self.fonts.cell_height);
        (
            padding + width.saturating_sub(used.0) / 2,
            self.strip().height() as usize + padding + height.saturating_sub(used.1) / 2,
        )
    }

    fn cell(&self) -> (usize, usize) {
        (self.fonts.cell_width, self.fonts.cell_height)
    }

    fn layout(&mut self) {
        let size = self.window.inner_size();
        let Some(tab) = self.tabs.get(self.active) else { return };
        // A minimized window reports a tiny size, and programs would lose what they show in it.
        if size.width == 0 || size.height == 0 || self.window.is_minimized() == Some(true) {
            return;
        }
        let (size, visible) = self.grid(&tab.settings.appearance, tab.extra_rows());
        let cell = self.cell();
        let tab = &mut self.tabs[self.active];
        tab.visible = visible;
        tab.session.resize(size, cell);
        self.window.request_redraw();
    }

    fn fit_window(&mut self, settings: &Settings) {
        if self.window.is_maximized() {
            return;
        }
        let scale = self.window.scale_factor();
        let padding = 2.0 * (settings.appearance.padding * scale).round();
        let bar = Strip { shown: settings.appearance.title_bar, ..self.strip() }.height();
        let mut size = PhysicalSize::new(
            (settings.window.cols * self.fonts.cell_width) as f64 + padding,
            (settings.window.rows * self.fonts.cell_height) as f64 + padding + bar,
        );
        if let Some(monitor) = self.window.current_monitor() {
            size.width = size.width.min(monitor.size().width as f64);
            size.height = size.height.min(monitor.size().height as f64);
        }
        let _ = self.window.request_inner_size(size);
    }

    fn use_fonts(&mut self, appearance: &Appearance) {
        let key = font_key(appearance, self.window.scale_factor());
        if key != self.font_key {
            self.fonts = build_fonts(&key);
            self.font_key = key;
        }
    }

    fn apply_window_style(&self) {
        win32::set_opacity(&self.window, self.settings().appearance.opacity);
    }

    fn redraw(&self) {
        self.window.request_redraw();
    }

    // Tabs

    fn add_tab(&mut self, saved: SavedTab) {
        let settings = self.config.resolve(Some(&saved.profile));
        self.report(&settings);
        self.use_fonts(&settings.appearance);
        let hidden = (settings.appearance.hide_top, settings.appearance.hide_bottom);
        let (size, visible) = self.grid(&settings.appearance, hidden);
        let mut tab = Tab::open(self.next_id, saved, settings, size, self.cell(), self.proxy.clone());
        tab.visible = visible;
        self.next_id += 1;
        self.tabs.push(tab);
        self.activate(self.tabs.len() - 1);
    }

    fn open_tab(&mut self, profile: Option<&str>) {
        let profile = profile.or(self.config.new_tab_profile()).unwrap_or(&self.settings().profile).to_owned();
        self.add_tab(SavedTab { profile, name: String::new(), cwd: self.start_cwd.clone() });
        self.save_session();
    }

    fn activate(&mut self, index: usize) {
        self.renaming = None;
        self.search = None;
        self.link = None;
        self.selecting = false;
        self.active = index.min(self.tabs.len() - 1);
        self.tabs[self.active].needs_attention = false;
        self.use_active_settings();
        self.save_session();
    }

    fn use_active_settings(&mut self) {
        let settings = self.settings().clone();
        self.shortcuts = settings
            .keys
            .iter()
            .filter_map(|(action, shortcut)| Some((Shortcut::parse(shortcut)?, action.clone())))
            .collect();
        self.use_fonts(&settings.appearance);
        if let Err(error) = self.background.load(&settings.appearance.background_image) {
            self.show_toast(error);
        }
        self.apply_window_style();
        self.layout();
        self.tabs[self.active].watch_cursor();
        if let Some(panel) = &mut self.panel {
            panel.refresh(&self.config, &self.tabs[self.active].settings.profile);
        }
    }

    fn close_tab(&mut self, index: usize) {
        let tab = self.tabs.remove(index);
        // Programs may take a moment to end, and the window should not freeze for that long.
        self.closing.retain(|thread| !thread.is_finished());
        self.closing.push(std::thread::spawn(move || drop(tab.session)));
        if self.tabs.is_empty() {
            // Tabs that were closed one by one do not come back.
            self.save_session();
            self.done = true;
            return;
        }
        self.activate(tabs::index_after_close(self.active, index, self.tabs.len()));
    }

    fn move_tab(&mut self, from: usize, to: usize) {
        let to = to.min(self.tabs.len() - 1);
        if from == to {
            return;
        }
        let active = self.tabs[self.active].id;
        let tab = self.tabs.remove(from);
        self.tabs.insert(to, tab);
        self.active = self.tabs.iter().position(|tab| tab.id == active).unwrap_or(0);
        self.save_session();
        self.redraw();
    }

    fn save_session(&mut self) {
        let Some((file, _)) = &self.session_file else { return };
        if self.tabs.first().is_some_and(|tab| !tab.settings.restore_tabs) {
            return;
        }
        let saved = SavedWindow { tabs: self.tabs.iter_mut().map(Tab::saved).collect(), active: self.active };
        if self.saved.as_ref() == Some(&saved) {
            return;
        }
        // Losing the tab list is not worth interrupting anyone for.
        let _ = serde_json::to_vec_pretty(&saved).map(|text| std::fs::write(file, text));
        self.saved = Some(saved);
    }

    fn report(&mut self, settings: &Settings) {
        let mut messages = settings.errors.clone();
        if !is_available(&settings.appearance.font_family) {
            messages.push(format!(
                "fontFamily \"{}\" is not installed; using the next one",
                settings.appearance.font_family
            ));
        }
        if !messages.is_empty() {
            self.show_toast(messages.join("\n"));
        }
    }

    fn show_toast(&mut self, message: String) {
        self.toast = Some((message, Instant::now() + TOAST));
        self.redraw();
    }

    pub fn reload_config(&mut self) {
        if self.config.reload() {
            self.apply_config();
        }
    }

    fn apply_config(&mut self) {
        language::choose(self.config.language());
        self.toast = None;
        self.profiles = self.config.profiles();
        self.launches = launches(&self.config);
        self.menu_open = false;
        let size = self.settings().window;
        for index in 0..self.tabs.len() {
            // A tab outlives its deleted profile and keeps the last settings.
            let profile = self.tabs[index].settings.profile.clone();
            if self.profiles.contains(&profile) {
                let settings = self.config.resolve(Some(&profile));
                if index == self.active {
                    self.report(&settings);
                }
                self.tabs[index].apply(settings);
            }
        }
        self.title_bar_override = None;
        self.use_active_settings();
        if self.settings().window != size {
            let settings = self.settings().clone();
            self.fit_window(&settings);
        }
    }

    // Timers

    pub fn run_timers(&mut self) {
        let now = Instant::now();
        for index in 0..self.tabs.len() {
            if self.tabs[index].settle_at.is_some_and(|at| at <= now) {
                self.tabs[index].keep_cursor_visible();
                if index == self.active {
                    self.layout();
                }
            }
        }
        if self.toast.as_ref().is_some_and(|(_, until)| *until <= now) {
            self.toast = None;
            self.redraw();
        }
        if self.blinks() && self.next_blink <= now {
            self.blink_on = !self.blink_on;
            self.next_blink = now + BLINK;
            self.redraw();
        }
    }

    pub fn next_timer(&self) -> Option<Instant> {
        let settle = self.tabs.iter().filter_map(|tab| tab.settle_at).min();
        let toast = self.toast.as_ref().map(|(_, until)| *until);
        let blink = self.blinks().then_some(self.next_blink);
        [settle, toast, blink].into_iter().flatten().min()
    }

    fn blinks(&self) -> bool {
        self.focused
            && self.tabs.get(self.active).is_some_and(|tab| {
                let term = tab.session.term.lock();
                term.cursor_style().blinking && term.mode().contains(TermMode::SHOW_CURSOR)
            })
    }

    fn show_cursor(&mut self) {
        self.blink_on = true;
        self.next_blink = Instant::now() + BLINK;
    }

    // Terminal

    pub fn terminal_event(&mut self, id: u64, event: TermEvent) {
        let Some(index) = self.tabs.iter().position(|tab| tab.id == id) else { return };
        let cell = self.cell();
        let tab = &mut self.tabs[index];
        match event {
            TermEvent::Wakeup => {
                tab.watch_cursor();
                if index == self.active {
                    // Lines have moved, so what was found on them has too.
                    self.link = None;
                    self.search_stale = true;
                    self.redraw();
                }
            }
            TermEvent::Bell => self.raise_attention(index),
            TermEvent::PtyWrite(text) => tab.session.write(text.into_bytes()),
            TermEvent::Title(title) => {
                if tab.set_program_title(Some(title)) {
                    self.raise_attention(index);
                }
                self.redraw();
            }
            TermEvent::ResetTitle => {
                tab.set_program_title(None);
                self.redraw();
            }
            TermEvent::ClipboardStore(_, text) => {
                if let Some(clipboard) = &mut self.clipboard {
                    let _ = clipboard.set_text(text);
                }
            }
            TermEvent::ColorRequest(index, format) => {
                let color = tab.session.term.lock().colors()[index].unwrap_or_else(|| {
                    let [_, r, g, b] = tab.theme.palette(index).to_be_bytes();
                    Rgb { r, g, b }
                });
                tab.session.write(format(color).into_bytes());
            }
            TermEvent::TextAreaSizeRequest(format) => {
                let size = tab.session.size();
                let reply = format(WindowSize {
                    num_lines: size.rows as u16,
                    num_cols: size.cols as u16,
                    cell_width: cell.0 as u16,
                    cell_height: cell.1 as u16,
                });
                tab.session.write(reply.into_bytes());
            }
            TermEvent::ChildExit(status) if !status.success() => {
                tab.exited = true;
                let code = status.code().unwrap_or_default();
                tab.session.print_failure(&format!("process exited with code {code}"));
                self.redraw();
            }
            // The last output has arrived by now. A failed program stays, so that it can be read.
            TermEvent::Exit if !tab.exited => self.close_tab(index),
            _ => (),
        }
    }

    fn raise_attention(&mut self, index: usize) {
        let watched = index == self.active && self.focused;
        let tab = &mut self.tabs[index];
        if tab.settings.notifications && !watched && !tab.needs_attention {
            tab.needs_attention = true;
            self.window.request_user_attention(Some(UserAttentionType::Informational));
            self.redraw();
        }
    }

    // Search

    fn open_search(&mut self) {
        // Both are at the right side of the window.
        if self.panel.is_some() {
            self.toggle_panel();
        }
        let search = self.search.get_or_insert_with(|| Search {
            input: TextInput::default(),
            focused: true,
            found: Vec::new(),
            current: 0,
        });
        search.focused = true;
        search.input.select_all();
        self.redraw();
    }

    fn refresh_search(&mut self) {
        let Some(search_bar) = &mut self.search else { return };
        search_bar.found = search(&*self.tabs[self.active].session.term.lock(), search_bar.input.text());
        search_bar.current = search_bar.current.min(search_bar.found.len().saturating_sub(1));
    }

    /// Starts from the newest output, because that is where one usually looks first.
    fn find_typed(&mut self) {
        self.refresh_search();
        if let Some(search) = &mut self.search {
            search.current = search.found.len().saturating_sub(1);
        }
        self.reveal_found();
    }

    fn find_next(&mut self, step: isize) {
        self.refresh_search();
        if let Some(search) = &mut self.search
            && !search.found.is_empty()
        {
            search.current = tabs::neighbor(search.current, step, search.found.len());
        }
        self.reveal_found();
    }

    /// Scrolls when the match is outside the window or in the rows that are hidden.
    fn reveal_found(&mut self) {
        let found = self.search.as_ref().and_then(|search| search.found.get(search.current));
        if let Some((start, _)) = found.copied() {
            let tab = &mut self.tabs[self.active];
            let hidden = tab.hidden().0 as i32;
            let mut term = tab.session.term.lock();
            let row = start.line.0 + term.grid().display_offset() as i32;
            let last = hidden + tab.visible as i32 - 1;
            if row < hidden {
                term.scroll_display(Scroll::Delta(hidden - row));
            } else if row > last {
                term.scroll_display(Scroll::Delta(last - row));
            }
            drop(term);
            tab.watch_cursor();
        }
        self.redraw();
    }

    // Settings screen

    pub fn panel_focused(&self) -> bool {
        self.panel.as_ref().is_some_and(|panel| panel.focused) && self.renaming.is_none()
    }

    pub fn panel_frame(&self) -> Frame {
        let strip = self.strip();
        let width = (PANEL_WIDTH * strip.scale).min(strip.width).round();
        let top = strip.height();
        let rect = Rect { x: strip.width - width, y: top, width, height: strip.window_height - top };
        let (cell, line) = (self.ui_fonts.cell_width as f64, self.ui_fonts.cell_height as f64);
        Frame { rect, scale: strip.scale, cell, line }
    }

    fn toggle_panel(&mut self) {
        if self.panel.is_some() {
            self.finish_field(false);
            self.panel = None;
        } else {
            self.search = None;
            self.panel = Some(Panel::open(&self.config, &self.settings().profile));
        }
        self.redraw();
    }

    fn finish_field(&mut self, keep_invalid: bool) {
        if let Some(action) = self.panel.as_mut().and_then(|panel| panel.finish(keep_invalid)) {
            self.perform(action);
        }
    }

    fn click_panel(&mut self, part: Part) {
        self.finish_field(false);
        let Some(panel) = &mut self.panel else { return };
        if let Part::Section(section) = part {
            panel.show_section(section);
            self.refresh_panel();
        } else if let Some(action) = panel.click(part) {
            self.perform(action);
        }
        self.redraw();
    }

    fn refresh_panel(&mut self) {
        let profile = self.settings().profile.clone();
        if let Some(panel) = &mut self.panel {
            panel.refresh(&self.config, &profile);
        }
        self.redraw();
    }

    pub fn save(&mut self, path: &[String], value: Option<Value>) {
        match self.config.change(path, value) {
            Ok(()) => self.apply_config(),
            Err(error) => self.show_toast(error),
        }
    }

    fn perform(&mut self, action: Action) {
        let Some(panel) = &mut self.panel else { return };
        match action {
            Action::Set(path, value) => self.save(&path, value),
            Action::Scope(scope) => {
                panel.set_scope(scope);
                self.refresh_panel();
            }
            Action::Scheme(scheme) => {
                panel.set_scheme(scheme);
                self.refresh_panel();
            }
            Action::AddProfile => match panel.new_name(&self.config.profiles()) {
                Ok(name) => self.save(&["profiles".into(), name], Some(json!({ "command": default_shell() }))),
                Err(error) => self.show_toast(error.into()),
            },
            Action::AddScheme => match panel.new_name(&self.config.schemes()) {
                Ok(name) => {
                    let colors = self.config.scheme_colors(panel.scheme());
                    panel.set_scheme(name.clone());
                    self.save(&["colorSchemes".into(), name], Some(colors.into()));
                }
                Err(error) => self.show_toast(error.into()),
            },
            Action::SaveGrid => {
                let tab = &self.tabs[self.active];
                let size = json!({ "cols": tab.session.size().cols.clamp(40, 500), "rows": tab.visible.clamp(5, 200) });
                self.save(&["window".into()], Some(size));
            }
            Action::PickFile(path, kind) => self.pick(path, move |owner| {
                let filter = match kind {
                    FileKind::Image => tr([
                        "Images\0*.png;*.jpg;*.jpeg;*.webp;*.gif;*.bmp\0",
                        "그림\0*.png;*.jpg;*.jpeg;*.webp;*.gif;*.bmp\0",
                    ]),
                    FileKind::Icon => {
                        tr(["Icons\0*.ico;*.png;*.jpg;*.jpeg;*.exe\0", "아이콘\0*.ico;*.png;*.jpg;*.jpeg;*.exe\0"])
                    }
                };
                win32::pick_file(owner, filter).map(Value::from)
            }),
            Action::PickColor(path, color) => self
                .pick(path, move |owner| win32::pick_color(owner, color).map(|color| format!("#{color:06x}").into())),
            Action::OpenFile => self.open_config(),
            Action::Close => self.toggle_panel(),
            Action::Nothing => (),
        }
    }

    /// Shows a dialog of Windows. It runs on a thread of its own, so that the terminal keeps going.
    fn pick(&self, path: KeyPath, dialog: impl FnOnce(isize) -> Option<Value> + Send + 'static) {
        let owner = win32::handle(&self.window) as isize;
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            if let Some(value) = dialog(owner) {
                // Fails only while the app is closing.
                let _ = proxy.send_event(AppEvent::Picked(path, value));
            }
        });
    }

    fn open_config(&mut self) {
        if let Err(error) = Command::new("explorer.exe").arg(&self.config.file).spawn() {
            self.show_toast(format!("could not open the config: {error}"));
        }
    }

    /// Takes every key while the settings screen has the keyboard.
    fn panel_key(&mut self, event: &KeyEvent) {
        let mods = self.modifiers;
        let frame = self.panel_frame();
        let Some(panel) = &mut self.panel else { return };
        let Some(editing) = &mut panel.editing else {
            match event.logical_key {
                Key::Named(NamedKey::Escape) if panel.list.is_some() => panel.list = None,
                Key::Named(NamedKey::Escape) => self.panel = None,
                Key::Named(NamedKey::Tab) => {
                    panel.edit_next(if mods.shift_key() { -1 } else { 1 });
                    panel.reveal(&frame);
                }
                Key::Named(NamedKey::PageDown) => panel.scroll(frame.rect.height / 2.0, &frame),
                Key::Named(NamedKey::PageUp) => panel.scroll(-frame.rect.height / 2.0, &frame),
                _ => (),
            }
            return self.redraw();
        };
        editing.invalid = false;
        match &event.logical_key {
            Key::Named(NamedKey::Escape) => panel.editing = None,
            Key::Named(NamedKey::Enter) => self.finish_field(true),
            Key::Named(NamedKey::Tab) => {
                let item = editing.item;
                self.finish_field(false);
                if let Some(panel) = self.panel.as_mut().filter(|panel| item < panel.items.len()) {
                    panel.edit(item);
                    panel.edit_next(if mods.shift_key() { -1 } else { 1 });
                    panel.reveal(&frame);
                }
            }
            _ if event.physical_key == KeyCode::KeyA && mods == ModifiersState::CONTROL => editing.input.select_all(),
            Key::Named(NamedKey::Space) => editing.input.insert(" "),
            Key::Named(key) => {
                if let Some(action) = panel.field_key(*key) {
                    self.perform(action);
                }
            }
            _ if mods.control_key() => (),
            _ => editing.input.insert(event.text.as_deref().unwrap_or_default()),
        }
        self.redraw();
    }

    /// Returns whether the key was meant as a new shortcut.
    fn record_shortcut(&mut self, code: Option<KeyCode>) -> bool {
        let mods = self.modifiers;
        let Some(panel) = self.panel.as_mut().filter(|panel| panel.focused) else { return false };
        let (Some(index), Some(code)) = (panel.recording, code) else { return false };
        let text = match code {
            KeyCode::Escape => {
                panel.recording = None;
                self.redraw();
                return true;
            }
            KeyCode::Backspace => Some(String::new()),
            _ => shortcut_text(code, mods),
        };
        if let Some(text) = text {
            panel.recording = None;
            let path = panel.items[index].path.clone();
            self.save(&path, Some(text.into()));
        }
        true
    }

    // Links

    fn update_link(&mut self) {
        let on_terminal = self.hit() == Hit::Terminal;
        let link = if self.modifiers.control_key() && on_terminal { self.link_at_mouse() } else { None };
        let cells = |link: &Option<Link>| link.as_ref().map(|link| link.cells.clone());
        if cells(&link) != cells(&self.link) {
            self.window.set_cursor(if link.is_some() { CursorIcon::Pointer } else { CursorIcon::Text });
            self.redraw();
        }
        self.link = link;
    }

    fn link_at_mouse(&self) -> Option<Link> {
        let (point, _) = self.point_at_mouse();
        let tab = &self.tabs[self.active];
        let term = tab.session.term.lock();
        let line = logical_line(&*term, point.line);
        if let Some(hyperlink) = term.grid()[point].hyperlink() {
            let same = |cell: &&Point| term.grid()[**cell].hyperlink().as_ref() == Some(&hyperlink);
            let cells = line.cells.iter().filter(same).copied().collect();
            return Some(Link { cells, target: address_target(hyperlink.uri())? });
        }
        drop(term);
        // The second half of a wide character belongs to the cell before it.
        let at = line.cells.iter().rposition(|cell| *cell <= point)?;
        if let Some((range, address)) = links::find_urls(&line.text).into_iter().find(|(range, _)| range.contains(&at))
        {
            return Some(Link { cells: line.cells[range].to_vec(), target: address });
        }
        let found = links::find_paths(&line.text).into_iter().find(|found| found.range.contains(&at))?;
        let folder = tab.folder_at(line.first).unwrap_or_else(|| tab.cwd().into());
        let file = links::existing_file(&folder, &found.path)?;
        let target = file_target(&file, found.line, found.column);
        Some(Link { cells: line.cells[found.range].to_vec(), target })
    }

    fn send(&mut self, bytes: Vec<u8>) {
        self.show_cursor();
        let tab = &self.tabs[self.active];
        let mut term = tab.session.term.lock();
        term.scroll_display(Scroll::Bottom);
        term.selection = None;
        drop(term);
        if !tab.exited {
            tab.session.write(bytes);
        }
        self.redraw();
    }

    fn copy(&mut self) {
        let mut term = self.tabs[self.active].session.term.lock();
        if let (Some(text), Some(clipboard)) = (term.selection_to_string(), &mut self.clipboard)
            && !text.is_empty()
        {
            let _ = clipboard.set_text(text);
        }
        term.selection = None;
        drop(term);
        self.redraw();
    }

    fn paste(&mut self) {
        let Some(text) = self.clipboard.as_mut().and_then(|clipboard| clipboard.get_text().ok()) else { return };
        if let Some(input) = self.input() {
            input.insert(&text);
            return self.input_changed();
        }
        if self.panel_focused() {
            return;
        }
        let bracketed = self.tabs[self.active].session.term.lock().mode().contains(TermMode::BRACKETED_PASTE);
        self.send(keys::paste(&text, bracketed));
    }

    // Keyboard

    fn run(&mut self, action: &str) {
        match action {
            "newTab" => self.open_tab(None),
            "closeTab" => self.close_tab(self.active),
            "nextTab" => self.activate(tabs::neighbor(self.active, 1, self.tabs.len())),
            "previousTab" => self.activate(tabs::neighbor(self.active, -1, self.tabs.len())),
            "renameTab" => self.start_renaming(),
            "moveTabLeft" => self.move_tab(self.active, self.active.saturating_sub(1)),
            "moveTabRight" => self.move_tab(self.active, self.active + 1),
            "toggleHide" => {
                self.tabs[self.active].toggle_hiding();
                self.layout();
            }
            "toggleTitleBar" => {
                self.title_bar_override = Some(!self.title_bar_shown());
                self.layout();
            }
            "find" => self.open_search(),
            "minimize" => win32::minimize(&self.window),
            "newWindow" => self.open_window(),
            "openSettings" => self.toggle_panel(),
            "openConfig" => self.open_config(),
            "copy" => self.copy(),
            "paste" => self.paste(),
            "windowNextMonitor" => self.move_window(None),
            // Unknown names have been reported when the config was read.
            _ => {
                if let Some(spot) = spot(action) {
                    self.move_window(Some(spot));
                }
            }
        }
    }

    /// Moves the window on its screen, or to the same spot of the next screen.
    fn move_window(&mut self, wanted: Option<Spot>) {
        let screens: Vec<_> = self.window.available_monitors().collect();
        let Some(current) = self.window.current_monitor() else { return };
        let at = screens.iter().position(|screen| *screen == current).unwrap_or(0);
        let next = if wanted.is_some() { Some(&current) } else { screens.get((at + 1) % screens.len().max(1)) };
        let (Some(from), Some(to)) = (win32::work_area(&current), next.and_then(win32::work_area)) else { return };
        if wanted.is_none() && from == to {
            return self.show_toast(tr(["There is no other monitor.", "다른 모니터가 없습니다."]).into());
        }
        self.window.set_maximized(false);
        let outer = |window: &Window| {
            let (at, size) = (window.outer_position().unwrap_or_default(), window.outer_size());
            Area { x: at.x, y: at.y, width: size.width as i32, height: size.height as i32 }
        };
        let spot = wanted.unwrap_or_else(|| spot_of(outer(&self.window), from));
        // A screen with another zoom level changes the size on arrival, so the place is worked out again.
        for _ in 0..2 {
            let now = outer(&self.window);
            let target = place(to, (now.width, now.height), spot);
            if (target.width, target.height) != (now.width, now.height) {
                let _ = self.window.request_inner_size(PhysicalSize::new(target.width, target.height));
            }
            self.window.set_outer_position(PhysicalPosition::new(target.x, target.y));
        }
    }

    fn open_window(&mut self) {
        let mut command = Command::new(std::env::current_exe().unwrap_or_else(|_| "tweakterm.exe".into()));
        command.args(["--profile", &self.settings().profile, "--cwd", &self.start_cwd]);
        if let Some(config) = &self.config_option {
            command.arg("--config").arg(config);
        }
        if let Err(error) = command.spawn() {
            self.show_toast(format!("could not open a window: {error}"));
        }
    }

    fn start_renaming(&mut self) {
        if !self.title_bar_shown() {
            self.title_bar_override = Some(true);
            self.layout();
        }
        self.renaming = Some(TextInput::new(&self.tabs[self.active].title()));
        self.redraw();
    }

    fn finish_renaming(&mut self) {
        if let Some(name) = self.renaming.take() {
            let tab = &mut self.tabs[self.active];
            if name.text() != tab.title() {
                tab.rename(name.text());
            }
            self.save_session();
            self.redraw();
        }
    }

    /// The text field that has the keyboard, if any.
    fn input(&mut self) -> Option<&mut TextInput> {
        let search = self.search.as_mut().filter(|search| search.focused).map(|search| &mut search.input);
        let panel = self.panel.as_mut().filter(|panel| panel.focused);
        let field = panel.and_then(|panel| panel.editing.as_mut()).map(|editing| &mut editing.input);
        self.renaming.as_mut().or(field).or(search)
    }

    fn input_changed(&mut self) {
        if self.renaming.is_none() && !self.panel_focused() {
            self.find_typed();
        }
        self.redraw();
    }

    /// Returns whether a text field took the key.
    fn type_text(&mut self, event: &KeyEvent) -> bool {
        let mods = self.modifiers;
        let renaming = self.renaming.is_some();
        let Some(input) = self.input() else { return false };
        let before = input.text().to_owned();
        match &event.logical_key {
            Key::Named(NamedKey::Enter) if renaming => self.finish_renaming(),
            Key::Named(NamedKey::Enter) => self.find_next(if mods.shift_key() { 1 } else { -1 }),
            Key::Named(NamedKey::Escape) if renaming => self.renaming = None,
            Key::Named(NamedKey::Escape) => self.search = None,
            Key::Named(key) if input.key(*key) => (),
            _ if event.physical_key == KeyCode::KeyA && mods == ModifiersState::CONTROL => input.select_all(),
            _ if mods.control_key() => (),
            _ => input.insert(event.text.as_deref().unwrap_or_default()),
        }
        if self.input().is_some_and(|input| input.text() != before) {
            self.input_changed();
        }
        self.redraw();
        true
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
        if mods.control_key() && code.is_some() {
            if code == self.held && !event.repeat {
                return;
            }
            self.held = code;
        }
        if self.record_shortcut(code) {
            return;
        }
        if self.menu_open && event.logical_key == Key::Named(NamedKey::Escape) {
            self.menu_open = false;
            return self.redraw();
        }
        if let Some(code) = code {
            let copies = code == KeyCode::KeyC && mods == ModifiersState::CONTROL;
            if copies && let Some(text) = self.input().map(|input| input.text().to_owned()) {
                if let Some(clipboard) = &mut self.clipboard {
                    let _ = clipboard.set_text(text);
                }
                return;
            }
            if copies && self.tabs[self.active].has_selection() {
                return self.copy();
            }
            let bound = self.shortcuts.iter().find(|(shortcut, _)| shortcut.matches(code, mods));
            if let Some(action) = bound.map(|(_, action)| action.clone()) {
                return self.run(&action);
            }
        }
        if self.panel_focused() {
            return self.panel_key(&event);
        }
        if self.type_text(&event) {
            return;
        }
        if mods == ModifiersState::SHIFT
            && let Key::Named(key @ (NamedKey::PageUp | NamedKey::PageDown)) = event.logical_key
        {
            return self.scroll(if key == NamedKey::PageUp { Scroll::PageUp } else { Scroll::PageDown });
        }
        let app_cursor = self.tabs[self.active].session.term.lock().mode().contains(TermMode::APP_CURSOR);
        if let Some(bytes) = keys::encode(&event.logical_key, code, event.text.as_deref(), mods, app_cursor) {
            self.send(bytes);
        }
    }

    fn ime(&mut self, event: Ime) {
        match event {
            Ime::Preedit(text, _) => self.preedit = text,
            Ime::Commit(text) => {
                self.preedit.clear();
                let panel_focused = self.panel_focused();
                match self.input() {
                    Some(input) => {
                        input.insert(&text);
                        self.input_changed();
                    }
                    None if panel_focused => (),
                    None => self.send(text.into_bytes()),
                }
            }
            Ime::Disabled => self.preedit.clear(),
            Ime::Enabled => (),
        }
        self.redraw();
    }

    // Mouse

    fn scroll(&mut self, scroll: Scroll) {
        let tab = &mut self.tabs[self.active];
        tab.session.term.lock().scroll_display(scroll);
        tab.watch_cursor();
        self.redraw();
    }

    fn wheel(&mut self, delta: MouseScrollDelta) {
        self.wheel += match delta {
            MouseScrollDelta::LineDelta(_, y) => y as f64 * 3.0,
            MouseScrollDelta::PixelDelta(position) => position.y / self.fonts.cell_height as f64,
        };
        let lines = self.wheel.trunc() as i32;
        self.wheel -= lines as f64;
        if lines == 0 {
            return;
        }
        if let Hit::Panel(_) = self.hit() {
            let frame = self.panel_frame();
            if let Some(panel) = &mut self.panel {
                panel.scroll(-24.0 * frame.scale * lines as f64, &frame);
            }
            return self.redraw();
        }
        self.link = None;
        let session = &self.tabs[self.active].session;
        let mode = *session.term.lock().mode();
        let count = lines.unsigned_abs() as usize;
        if mode.intersects(TermMode::MOUSE_MODE) && !self.modifiers.shift_key() {
            let point = self.point_at_mouse().0;
            // One report per notch, as programs scroll several lines for each.
            for _ in 0..count.div_ceil(3) {
                self.report_mouse(if lines > 0 { 64 } else { 65 }, true, false, point);
            }
        } else if mode.contains(TermMode::ALT_SCREEN | TermMode::ALTERNATE_SCROLL) {
            let arrow = if lines > 0 { "\x1bOA" } else { "\x1bOB" };
            session.write(arrow.repeat(count).into_bytes());
        } else {
            self.scroll(Scroll::Delta(lines));
        }
    }

    fn report_mouse(&self, button: u8, pressed: bool, moved: bool, point: Point) {
        let session = &self.tabs[self.active].session;
        let sgr = session.term.lock().mode().contains(TermMode::SGR_MOUSE);
        let cell = (point.column.0, point.line.0.max(0) as usize);
        session.write(keys::mouse_report(button, pressed, moved, self.modifiers, cell, sgr));
    }

    /// Passes a press on to a program that asked for the mouse. Shift keeps it for selecting text.
    fn forward_press(&mut self, button: u8) -> bool {
        let mode = *self.tabs[self.active].session.term.lock().mode();
        if !mode.intersects(TermMode::MOUSE_MODE) || self.modifiers.shift_key() {
            return false;
        }
        let point = self.point_at_mouse().0;
        self.report_mouse(button, true, false, point);
        self.forwarded = Some(button);
        true
    }

    fn forward_release(&mut self) {
        if let Some(button) = self.forwarded.take() {
            self.report_mouse(button, false, false, self.point_at_mouse().0);
        }
    }

    fn forward_motion(&mut self) {
        let mode = *self.tabs[self.active].session.term.lock().mode();
        let button = self.forwarded;
        let wanted = mode.contains(TermMode::MOUSE_MOTION) || (mode.contains(TermMode::MOUSE_DRAG) && button.is_some());
        let point = self.point_at_mouse().0;
        if wanted && self.last_reported != point && !self.modifiers.shift_key() {
            self.last_reported = point;
            self.report_mouse(button.unwrap_or(3), true, true, point);
        }
    }

    fn press_other(&mut self, button: MouseButton) {
        let hit = self.hit();
        match (button, hit) {
            (MouseButton::Middle, Hit::Tab(index) | Hit::TabClose(index)) => self.close_tab(index),
            (MouseButton::Middle, Hit::Terminal) => {
                self.forward_press(1);
            }
            (MouseButton::Right, Hit::Terminal) => {
                self.forward_press(2);
            }
            _ => (),
        }
    }

    fn hit(&self) -> Hit {
        let hit = self.strip().hit(self.mouse.x, self.mouse.y);
        let frame = self.panel_frame();
        match &self.panel {
            Some(panel)
                if frame.rect.contains(self.mouse.x, self.mouse.y)
                    && !matches!(hit, Hit::Edge(_) | Hit::MenuItem(_)) =>
            {
                Hit::Panel(panel.hit(self.mouse.x, self.mouse.y, &frame))
            }
            _ => hit,
        }
    }

    /// The cell under the mouse in the terminal grid, and the half of it the mouse is in.
    fn point_at_mouse(&self) -> (Point, Side) {
        let (left, top) = self.origin();
        let tab = &self.tabs[self.active];
        let x = (self.mouse.x - left as f64).max(0.0) / self.fonts.cell_width as f64;
        let y = (self.mouse.y - top as f64).max(0.0) / self.fonts.cell_height as f64;
        let row = (y as usize).min(tab.visible - 1) + tab.first_row();
        let term = tab.session.term.lock();
        let column = Column((x as usize).min(term.columns() - 1));
        let side = if x.fract() < 0.5 && (x as usize) < term.columns() { Side::Left } else { Side::Right };
        let line = row.min(term.screen_lines() - 1) as i32 - term.grid().display_offset() as i32;
        (Point::new(Line(line), column), side)
    }

    fn press(&mut self) {
        let hit = self.hit();
        let near = |at: PhysicalPosition<f64>| (at.x - self.mouse.x).hypot(at.y - self.mouse.y) < DRAG_THRESHOLD;
        let double =
            self.last_press.is_some_and(|(time, last, at)| last == hit && time.elapsed() < DOUBLE_CLICK && near(at));
        self.last_press = (!double).then_some((Instant::now(), hit, self.mouse));
        let menu_was_open = std::mem::take(&mut self.menu_open);
        if !(self.renaming.is_some() && hit == Hit::Tab(self.active)) {
            self.finish_renaming();
        }
        if let Some(panel) = &mut self.panel {
            panel.focused = matches!(hit, Hit::Panel(_));
            if !panel.focused {
                panel.recording = None;
                panel.list = None;
                self.finish_field(false);
            }
        }
        self.redraw();
        match hit {
            Hit::Tab(index) if double => {
                self.activate(index);
                self.start_renaming();
            }
            Hit::Tab(index) => {
                if index != self.active {
                    self.activate(index);
                }
                self.drag = Some(Drag { id: self.tabs[index].id, moving: false, start: self.mouse.x });
            }
            Hit::MenuItem(index) => {
                let profile = self.profiles[index].clone();
                self.open_tab(Some(&profile));
            }
            Hit::Menu => self.menu_open = !menu_was_open,
            Hit::Drag if double => self.window.set_maximized(!self.window.is_maximized()),
            Hit::Drag => {
                let _ = self.window.drag_window();
            }
            Hit::Edge(direction) => {
                let _ = self.window.drag_resize_window(direction);
            }
            Hit::SearchPrevious => self.find_next(-1),
            Hit::SearchNext => self.find_next(1),
            Hit::SearchClose => self.search = None,
            Hit::SearchInput => self.open_search(),
            Hit::Terminal => {
                if let Some(search) = &mut self.search {
                    search.focused = false;
                }
                self.update_link();
                if let Some(link) = &self.link {
                    if let Err(error) = win32::open(&link.target) {
                        self.show_toast(format!("could not open the link: {error}"));
                    }
                    return;
                }
                if self.forward_press(0) {
                    return;
                }
                let (point, side) = self.point_at_mouse();
                let kind = if double { SelectionType::Semantic } else { SelectionType::Simple };
                let term = &self.tabs[self.active].session.term;
                term.lock().selection = Some(Selection::new(kind, point, side));
                self.selecting = true;
            }
            // Buttons act on release, so that a press can still be taken back.
            _ => (),
        }
    }

    fn release(&mut self) {
        self.forward_release();
        self.selecting = false;
        self.drag = None;
        self.redraw();
        let hit = self.hit();
        if self.last_press.is_none_or(|(_, pressed, _)| pressed != hit) {
            return;
        }
        match hit {
            Hit::TabClose(index) => self.close_tab(index),
            Hit::NewTab => self.open_tab(None),
            Hit::Settings => self.toggle_panel(),
            Hit::Panel(part) => self.click_panel(part),
            Hit::Minimize => win32::minimize(&self.window),
            Hit::Maximize => self.window.set_maximized(!self.window.is_maximized()),
            Hit::Close => self.done = true,
            _ => (),
        }
        if matches!(hit, Hit::TabClose(_) | Hit::NewTab | Hit::Settings | Hit::Panel(_)) {
            // Two quick clicks on these are two clicks, not a double click.
            self.last_press = None;
        }
    }

    fn mouse_moved(&mut self, position: PhysicalPosition<f64>) {
        self.mouse = position;
        if self.selecting {
            let (point, side) = self.point_at_mouse();
            if let Some(selection) = &mut self.tabs[self.active].session.term.lock().selection {
                selection.update(point, side);
            }
            return self.redraw();
        }
        if let Some(drag) = &mut self.drag {
            drag.moving |= (position.x - drag.start).abs() >= DRAG_THRESHOLD;
            let (id, moving) = (drag.id, drag.moving);
            if let Some(from) = self.tabs.iter().position(|tab| tab.id == id).filter(|_| moving) {
                let strip = self.strip();
                let others = (0..self.tabs.len()).filter(|index| *index != from).map(|index| strip.tab(index).center());
                self.move_tab(from, tabs::drop_index(others, position.x));
                self.redraw();
            }
            return;
        }
        let hover = self.hit();
        if self.forwarded.is_some() || hover == Hit::Terminal {
            self.forward_motion();
        }
        if hover != self.hover {
            self.hover = hover;
            self.window.set_cursor(match hover {
                Hit::Edge(direction) => CursorIcon::from(direction),
                Hit::Terminal => CursorIcon::Text,
                _ => CursorIcon::Default,
            });
            self.redraw();
        }
        self.update_link();
    }

    pub fn window_event(&mut self, event: WindowEvent) -> Result<(), softbuffer::SoftBufferError> {
        if self.tabs.is_empty() {
            return Ok(());
        }
        match event {
            WindowEvent::CloseRequested => self.done = true,
            WindowEvent::RedrawRequested => {
                if std::mem::take(&mut self.search_stale) {
                    self.refresh_search();
                }
                return self.draw();
            }
            WindowEvent::Resized(_) => self.layout(),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                self.ui_fonts = ui_fonts(scale_factor);
                let appearance = self.settings().appearance.clone();
                self.use_fonts(&appearance);
                self.layout();
            }
            WindowEvent::Focused(focused) => {
                self.focused = focused;
                self.held = None;
                self.show_cursor();
                let tab = &mut self.tabs[self.active];
                if tab.session.term.lock().mode().contains(TermMode::FOCUS_IN_OUT) {
                    tab.session.write(if focused { "\x1b[I" } else { "\x1b[O" }.as_bytes());
                }
                if focused {
                    tab.needs_attention = false;
                    self.apply_window_style();
                } else {
                    // Shells change folders without telling, so the folders are read again here.
                    self.save_session();
                    self.menu_open = false;
                }
                self.redraw();
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers.state();
                self.update_link();
            }
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } => self.key(event),
            WindowEvent::Ime(event) => self.ime(event),
            WindowEvent::CursorMoved { position, .. } => self.mouse_moved(position),
            WindowEvent::CursorLeft { .. } if self.drag.is_none() && !self.selecting => {
                self.hover = Hit::Terminal;
                self.redraw();
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => self.press(),
            WindowEvent::MouseInput { state: ElementState::Released, button: MouseButton::Left, .. } => self.release(),
            WindowEvent::MouseInput { state: ElementState::Pressed, button, .. } => self.press_other(button),
            WindowEvent::MouseInput { state: ElementState::Released, .. } => self.forward_release(),
            WindowEvent::MouseWheel { delta, .. } => self.wheel(delta),
            _ => (),
        }
        Ok(())
    }
}
