use std::num::NonZeroU32;
use std::rc::Rc;

use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::Point;
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::vte::ansi::CursorShape;
use image::RgbaImage;
use winit::dpi::{PhysicalPosition, PhysicalSize};

use crate::canvas::{Canvas, cells, fit};
use crate::draw_settings::{self, Style};
use crate::font::Fonts;
use crate::input::TextInput;
use crate::strip::{Hit, Rect, Strip};
use crate::tab::Tab;
use crate::theme::{Theme, blend};
use crate::view::{Link, Search, View};

const MATCH: u32 = 0x5c4a1e;
const CURRENT_MATCH: u32 = 0xb5651d;
const ATTENTION: u32 = 0xff9f43;

/// State of the window that only matters for drawing.
struct Look<'a> {
    strip: Strip,
    hover: Hit,
    dragging: Option<u64>,
    renaming: Option<&'a TextInput>,
    search: Option<&'a Search>,
    link: Option<&'a Link>,
    /// Whether text being composed belongs to a field rather than the terminal.
    typing: bool,
    preedit: &'a str,
    active: usize,
}

impl View {
    pub fn draw(&mut self) -> Result<(), softbuffer::SoftBufferError> {
        let size = self.window.inner_size();
        let (Some(width), Some(height)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return Ok(());
        };
        let look = Look {
            strip: self.strip(),
            hover: self.hover,
            dragging: self.drag.as_ref().filter(|drag| drag.moving).map(|drag| drag.id),
            renaming: self.renaming.as_ref(),
            search: self.search.as_ref(),
            link: self.link.as_ref(),
            typing: self.renaming.is_some()
                || self.search.as_ref().is_some_and(|search| search.focused)
                || self.panel_focused(),
            preedit: &self.preedit,
            active: self.active,
        };
        let origin = self.origin();
        let frame = self.panel_frame();
        let cursor_on = !self.focused || self.blink_on;
        let Some(tab) = self.tabs.get(self.active) else { return Ok(()) };
        self.surface.resize(width, height)?;
        let mut buffer = self.surface.buffer_mut()?;
        let mut canvas = Canvas { pixels: &mut buffer, width: size.width as usize, height: size.height as usize };
        let opacity = tab.settings.appearance.background_image_opacity;
        match self.background.pixels((size.width, size.height), opacity, tab.theme.background) {
            Some(pixels) => canvas.pixels.copy_from_slice(pixels),
            None => canvas.pixels.fill(tab.theme.background),
        }
        let icon_size = (16.0 * look.strip.scale).round() as u32;
        let icons: Vec<_> = self.tabs.iter().map(|tab| self.icons.get(&tab.settings.launch, icon_size)).collect();

        let mut ime_area = terminal(&mut canvas, &mut self.fonts, tab, origin, &look, cursor_on, self.focused);
        if look.strip.shown {
            ime_area = title_bar(&mut canvas, &mut self.ui_fonts, &self.tabs, &icons, &look).or(ime_area);
        }
        if let Some(search) = look.search {
            ime_area = search_bar(&mut canvas, &mut self.ui_fonts, search, &tab.theme, &look).or(ime_area);
        }
        if let Some(panel) = &self.panel {
            let style = Style { theme: &tab.theme, hover: self.hover, preedit: &self.preedit };
            ime_area = draw_settings::panel(&mut canvas, &mut self.ui_fonts, panel, &frame, &style).or(ime_area);
        }
        if look.strip.menu.is_some() {
            let icons: Vec<_> = self.launches.iter().map(|launch| self.icons.get(launch, icon_size)).collect();
            menu(&mut canvas, &mut self.ui_fonts, &self.profiles, &icons, &tab.theme, &look);
        }
        if let Some((message, _)) = &self.toast {
            toast(&mut canvas, &mut self.ui_fonts, message, &tab.theme, look.strip.scale);
        }
        if let Some((x, y, height)) = ime_area {
            let area = PhysicalSize::new(1, height as u32);
            self.window.set_ime_cursor_area(PhysicalPosition::new(x as i32, y as i32), area);
        }
        self.window.pre_present_notify();
        buffer.present()
    }
}

/// Returns where text being composed belongs, as x, y and height.
fn terminal(
    canvas: &mut Canvas,
    fonts: &mut Fonts,
    tab: &Tab,
    (left, top): (usize, usize),
    look: &Look,
    cursor_on: bool,
    focused: bool,
) -> Option<(usize, usize, usize)> {
    let theme = &tab.theme;
    let preedit = if look.typing { "" } else { look.preedit };
    let first = tab.first_row() as i32;
    let (cell_width, cell_height) = (fonts.cell_width, fonts.cell_height);
    let term = tab.session.term.lock();
    let blinking = term.cursor_style().blinking;
    let right = left + term.columns() * cell_width;
    let content = term.renderable_content();
    let place = |point: Point| {
        let row = usize::try_from(point.line.0 + content.display_offset as i32 - first).ok()?;
        (row < tab.visible).then_some((left + point.column.0 * cell_width, top + row * cell_height))
    };
    let shape = match content.cursor.shape {
        CursorShape::Block if !focused => CursorShape::HollowBlock,
        shape => shape,
    };
    let cursor_shown = shape != CursorShape::Hidden && preedit.is_empty() && (cursor_on || !blinking);
    let line = (cell_height / 16).max(1);

    for cell in content.display_iter {
        let Some((x, y)) = place(cell.point) else { continue };
        if cell.flags.intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER) {
            continue;
        }
        let mut foreground = theme.resolve(cell.fg, content.colors);
        let mut background = theme.resolve(cell.bg, content.colors);
        if cell.flags.contains(Flags::INVERSE) {
            std::mem::swap(&mut foreground, &mut background);
        }
        if cell.flags.contains(Flags::DIM) {
            foreground = blend(background, foreground, 160);
        }
        if let Some(search) = look.search {
            // Matches are in the order of the output, so only one of them can hold the cell.
            let at = search.found.partition_point(|(_, end)| *end < cell.point);
            if search.found.get(at).is_some_and(|(start, _)| *start <= cell.point) {
                (foreground, background) = (0xffffff, if at == search.current { CURRENT_MATCH } else { MATCH });
            }
        }
        if content.selection.is_some_and(|range| range.contains(cell.point)) {
            background = theme.selection;
        }
        if cursor_shown && shape == CursorShape::Block && cell.point == content.cursor.point {
            (foreground, background) = (theme.background, theme.cursor);
        }
        let wide = cell_width * if cell.flags.contains(Flags::WIDE_CHAR) { 2 } else { 1 };
        if background != theme.background {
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
        let linked = look.link.is_some_and(|link| link.cells.contains(&cell.point));
        if linked || cell.flags.intersects(Flags::ALL_UNDERLINES) {
            canvas.rect(x, y + fonts.baseline as usize + line, wide, line, foreground);
        }
        if cell.flags.contains(Flags::STRIKEOUT) {
            canvas.rect(x, y + cell_height / 2, wide, line, foreground);
        }
    }

    let (mut x, y) = place(content.cursor.point)?;
    let thick = (cell_height / 12).max(2);
    if cursor_shown {
        match shape {
            CursorShape::Beam => canvas.rect(x, y, thick, cell_height, theme.cursor),
            CursorShape::Underline => canvas.rect(x, y + cell_height - thick, cell_width, thick, theme.cursor),
            CursorShape::HollowBlock => canvas.outline(x, y, cell_width, cell_height, line, theme.cursor),
            _ => (),
        }
    }
    let area = (x, y, cell_height);
    for character in preedit.chars() {
        let wide = cell_width * cells(character);
        x = x.min(right.saturating_sub(wide));
        canvas.rect(x, y, wide, cell_height, theme.selection);
        canvas.character(fonts, x, y, character, false, theme.foreground);
        canvas.rect(x, y + cell_height - thick, wide, thick, theme.cursor);
        x += wide;
    }
    Some(area)
}

pub fn pixels(rect: Rect) -> (usize, usize, usize, usize) {
    (rect.x as usize, rect.y as usize, rect.width as usize, rect.height as usize)
}

pub fn icon(canvas: &mut Canvas, fonts: &mut Fonts, rect: Rect, symbol: char, color: u32) {
    let (x, y, width, height) = pixels(rect);
    let Some(place) = fonts.glyph(symbol, false).map(|image| image.placement) else { return };
    let left = x as i32 + (width as i32 - place.width as i32) / 2 - place.left;
    let top = y as i32 + (height as i32 - place.height as i32) / 2 + place.top - fonts.baseline;
    canvas.character(fonts, left.max(0) as usize, top.max(0) as usize, symbol, false, color);
}

/// Returns where a tab name is being typed.
fn title_bar(
    canvas: &mut Canvas,
    fonts: &mut Fonts,
    tabs: &[Tab],
    icons: &[Option<Rc<RgbaImage>>],
    look: &Look,
) -> Option<(usize, usize, usize)> {
    let Look { strip, hover, .. } = look;
    let theme = &tabs[look.active].theme;
    let scale = strip.scale;
    let gap = (12.0 * scale) as usize;
    let mut typing = None;
    for (index, tab) in tabs.iter().enumerate() {
        let (x, y, width, height) = pixels(strip.tab(index));
        let close = strip.tab_close(index);
        let selected = index == look.active;
        if look.dragging == Some(tab.id) {
            canvas.rect(x, y, width, height, theme.muted(30));
        }
        if tab.needs_attention {
            let dot = (6.0 * scale) as usize;
            canvas.rect(x + (gap - dot) / 2, y + (height - dot) / 2, dot, dot, ATTENTION);
        }
        let hovered = matches!(hover, Hit::Tab(at) | Hit::TabClose(at) if *at == index);
        let color = theme.muted(if selected {
            255
        } else if hovered {
            204
        } else {
            140
        });
        if selected {
            let line = (2.0 * scale) as usize;
            canvas.rect(x, y + height - line, width, line, theme.muted(153));
        }
        let text_y = y + (height - fonts.cell_height) / 2;
        let mut x = x;
        if let Some(icon) = icons.get(index).and_then(Option::as_ref) {
            let top = y + (height - icon.height() as usize) / 2;
            canvas.picture((x + gap) as i32, top as i32, icon.width() as usize, icon.as_raw());
            x += icon.width() as usize + gap / 2;
        }
        let right = pixels(strip.tab(index)).0 + width;
        let end = close.map_or(right - gap / 2, |close| close.x as usize);
        let limit = end.saturating_sub(x + gap) / fonts.cell_width;
        match look.renaming.filter(|_| selected) {
            Some(name) => {
                canvas.outline(x + gap / 2, text_y - 3, end - x - gap / 2, fonts.cell_height + 6, 1, theme.muted(102));
                typing = Some(field(canvas, fonts, (x + gap, text_y), limit, name, look.preedit, theme, scale));
            }
            None => {
                canvas.text(fonts, x + gap, text_y, &fit(&tab.title(), limit), color);
            }
        }
        if let Some(close) = close {
            if *hover == Hit::TabClose(index) {
                let (x, y, width, height) = pixels(close);
                canvas.rect(x, y, width, height, theme.muted(38));
            }
            icon(canvas, fonts, close, '\u{e8bb}', color);
        }
    }
    let maximize = if strip.maximized { '\u{e923}' } else { '\u{e922}' };
    for (hit, symbol) in [
        (Hit::NewTab, '\u{e710}'),
        (Hit::Menu, '\u{e70d}'),
        (Hit::Settings, '\u{e713}'),
        (Hit::Minimize, '\u{e921}'),
        (Hit::Maximize, maximize),
        (Hit::Close, '\u{e8bb}'),
    ] {
        let rect = strip.button(hit);
        let danger = hit == Hit::Close && *hover == hit;
        if *hover == hit {
            let (x, y, width, height) = pixels(rect);
            canvas.rect(x, y, width, height, if danger { 0xc42b1c } else { theme.muted(38) });
        }
        icon(canvas, fonts, rect, symbol, if danger { 0xffffff } else { theme.foreground });
    }
    typing
}

/// Text with a caret. Returns where the caret is, as x, y and height.
#[allow(clippy::too_many_arguments)]
pub fn field(
    canvas: &mut Canvas,
    fonts: &mut Fonts,
    (x, y): (usize, usize),
    limit: usize,
    input: &TextInput,
    preedit: &str,
    theme: &Theme,
    scale: f64,
) -> (usize, usize, usize) {
    // Keep the caret in sight, because that is where typing happens.
    let before = format!("{}{preedit}", input.before_caret());
    let mut room = limit.saturating_sub(1);
    let kept = before.char_indices().rev().take_while(|(_, character)| {
        let width = cells(*character);
        let fits = width <= room;
        room = room.saturating_sub(width);
        fits
    });
    let start = kept.last().map_or(before.len(), |(at, _)| at);
    let shown = &before[start..];
    let used = shown.chars().map(cells).sum::<usize>();
    let after = fit(&input.text()[input.before_caret().len()..], limit.saturating_sub(used));
    if input.is_selected() && preedit.is_empty() {
        canvas.rect(x, y, used * fonts.cell_width, fonts.cell_height, theme.selection);
    }
    let caret = canvas.text(fonts, x, y, shown, theme.foreground);
    canvas.text(fonts, caret, y, &after, theme.foreground);
    canvas.rect(caret, y, scale.ceil() as usize, fonts.cell_height, theme.cursor);
    (caret, y, fonts.cell_height)
}

/// Returns where the text is being typed.
fn search_bar(
    canvas: &mut Canvas,
    fonts: &mut Fonts,
    search: &Search,
    theme: &Theme,
    look: &Look,
) -> Option<(usize, usize, usize)> {
    let scale = look.strip.scale;
    let gap = (12.0 * scale) as usize;
    let (x, y, width, height) = pixels(look.strip.search(None));
    canvas.rect(x, y, width, height, theme.muted(20));
    canvas.outline(x, y, width, height, scale.ceil() as usize, theme.muted(64));
    for (hit, symbol) in
        [(Hit::SearchPrevious, '\u{e70e}'), (Hit::SearchNext, '\u{e70d}'), (Hit::SearchClose, '\u{e8bb}')]
    {
        let rect = look.strip.search(Some(hit));
        if look.hover == hit {
            let (x, y, width, height) = pixels(rect);
            canvas.rect(x, y, width, height, theme.muted(50));
        }
        icon(canvas, fonts, rect, symbol, theme.foreground);
    }
    let count = match (search.input.text().is_empty(), search.found.len()) {
        (true, _) => String::new(),
        (_, 0) => "없음".into(),
        (_, count) => format!("{}/{count}", search.current + 1),
    };
    let text_y = y + (height - fonts.cell_height) / 2;
    let end = look.strip.search(Some(Hit::SearchPrevious)).x as usize - gap / 2;
    let count_x = end.saturating_sub(count.chars().map(cells).sum::<usize>() * fonts.cell_width);
    canvas.text(fonts, count_x, text_y, &count, theme.muted(180));
    let limit = count_x.saturating_sub(x + 2 * gap) / fonts.cell_width;
    if search.input.text().is_empty() && !(search.focused && !look.preedit.is_empty()) {
        canvas.text(fonts, x + gap, text_y, &fit("출력에서 찾기", limit), theme.muted(110));
    }
    if search.focused {
        let place = (x + gap, text_y);
        return Some(field(canvas, fonts, place, limit, &search.input, look.preedit, theme, scale));
    }
    canvas.text(fonts, x + gap, text_y, &fit(search.input.text(), limit), theme.muted(180));
    None
}

fn menu(
    canvas: &mut Canvas,
    fonts: &mut Fonts,
    profiles: &[String],
    icons: &[Option<Rc<RgbaImage>>],
    theme: &Theme,
    look: &Look,
) {
    for (index, profile) in profiles.iter().enumerate() {
        let (x, y, width, height) = pixels(look.strip.menu_item(index));
        canvas.rect(x, y, width, height, theme.muted(if look.hover == Hit::MenuItem(index) { 60 } else { 25 }));
        let gap = (12.0 * look.strip.scale) as usize;
        if let Some(icon) = icons.get(index).and_then(Option::as_ref) {
            let top = y + (height - icon.height() as usize) / 2;
            canvas.picture((x + gap) as i32, top as i32, icon.width() as usize, icon.as_raw());
        }
        // Names line up, whether or not a profile has an icon.
        let indent = (24.0 * look.strip.scale) as usize;
        let text = fit(profile, width.saturating_sub(2 * gap + indent) / fonts.cell_width);
        canvas.text(fonts, x + gap + indent, y + (height - fonts.cell_height) / 2, &text, theme.foreground);
    }
}

fn toast(canvas: &mut Canvas, fonts: &mut Fonts, message: &str, theme: &Theme, scale: f64) {
    let gap = (12.0 * scale) as usize;
    let limit = (canvas.width.saturating_sub(4 * gap)) / fonts.cell_width;
    let lines: Vec<_> = message.lines().map(|line| fit(line, limit)).collect();
    let longest = lines.iter().map(|line| line.chars().map(cells).sum::<usize>()).max().unwrap_or(0);
    let (width, height) = (longest * fonts.cell_width + 2 * gap, lines.len() * fonts.cell_height + 2 * gap);
    let (x, y) = (canvas.width.saturating_sub(width + gap), canvas.height.saturating_sub(height + gap));
    canvas.rect(x, y, width, height, theme.background);
    canvas.outline(x, y, width, height, scale.ceil() as usize, theme.muted(64));
    for (index, line) in lines.iter().enumerate() {
        canvas.text(fonts, x + gap, y + gap + index * fonts.cell_height, line, theme.foreground);
    }
}
