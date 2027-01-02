//! Draws the settings screen.
use crate::canvas::Canvas;
use crate::draw::{field, icon, pixels};
use crate::font::Fonts;
use crate::language::tr;
use crate::settings::{Control, Frame, Item, Panel, Part, SECTIONS, TextKind};
use crate::strip::{Hit, Rect};
use crate::theme::Theme;

const INVALID: u32 = 0xe5534b;

pub struct Style<'a> {
    pub theme: &'a Theme,
    pub hover: Hit,
    pub preedit: &'a str,
}

impl Style<'_> {
    fn is_over(&self, part: Part) -> bool {
        self.hover == Hit::Panel(part)
    }

    fn face(&self, part: Part) -> u32 {
        self.theme.muted(if self.is_over(part) { 60 } else { 34 })
    }
}

type Place = (usize, usize, usize);

/// Draws a filled box with text in it, at the left or in the middle.
fn boxed(canvas: &mut Canvas, fonts: &mut Fonts, rect: Rect, text: &str, centered: bool, face: u32, color: u32) {
    let (x, y, width, height) = pixels(rect);
    canvas.rect(x, y, width, height, face);
    let gap = height / 3;
    let text = fonts.fit(text, width.saturating_sub(if centered { 0 } else { 2 * gap }));
    let used = fonts.width(&text);
    let left = if centered { width.saturating_sub(used) / 2 } else { gap };
    canvas.text(fonts, x + left, y + height.saturating_sub(fonts.cell_height) / 2, &text, color);
}

/// Returns where text is being typed.
pub fn panel(canvas: &mut Canvas, fonts: &mut Fonts, panel: &Panel, frame: &Frame, style: &Style) -> Option<Place> {
    let theme = style.theme;
    let line = frame.scale.ceil() as usize;
    let (x, y, width, height) = pixels(frame.rect);
    let face = theme.muted(12);
    canvas.rect(x, y, width, height, face);

    let content = panel.content(frame);
    let typing = rows(canvas, fonts, panel, frame, style, face);
    let total = panel.total_height(frame);
    if total > content.height {
        let bar = Rect {
            x: content.x + content.width - 6.0 * frame.scale,
            y: content.y + content.height * panel.scroll_offset(frame) / total,
            width: 4.0 * frame.scale,
            height: content.height * content.height / total,
        };
        let (x, y, width, height) = pixels(bar);
        canvas.rect(x, y, width, height, theme.muted(70));
    }

    let close = panel.close_button(frame);
    let title = Rect { x: frame.rect.x + 8.0 * frame.scale, width: 100.0 * frame.scale, ..close };
    boxed(canvas, fonts, title, tr(["Settings", "설정"]), false, face, theme.foreground);
    boxed(
        canvas,
        fonts,
        panel.file_button(frame),
        tr(["Open file", "파일 열기"]),
        true,
        style.face(Part::OpenFile),
        theme.foreground,
    );
    if style.is_over(Part::Close) {
        let (x, y, width, height) = pixels(close);
        canvas.rect(x, y, width, height, theme.muted(50));
    }
    icon(canvas, fonts, close, '\u{e8bb}', theme.foreground);
    for (index, name) in SECTIONS.iter().enumerate() {
        let rect = panel.section_button(index, frame);
        let selected = index == panel.section;
        let shade = if style.is_over(Part::Section(index)) { theme.muted(34) } else { face };
        boxed(canvas, fonts, rect, tr(*name), true, shade, theme.muted(if selected { 255 } else { 150 }));
        let (x, y, width, height) = pixels(rect);
        let line = if selected { 2 * line } else { line };
        canvas.rect(x, y + height - line, width, line, theme.muted(if selected { 180 } else { 50 }));
    }
    canvas.rect(x, y, line, height, theme.muted(64));

    let entries = panel.entries(frame);
    if let Some(Control::Choice { options, selected }) = panel.list.map(|index| &panel.items[index].control) {
        for (index, (rect, (label, _))) in entries.iter().zip(options).enumerate() {
            let shade = theme.muted(if style.is_over(Part::Entry(index)) { 90 } else { 50 });
            let color = if *selected == Some(index) { theme.cursor } else { theme.foreground };
            boxed(canvas, fonts, *rect, label, false, shade, color);
        }
    }
    typing
}

/// Draws the rows that are in sight, cut off at the edges of the part that scrolls.
fn rows(
    canvas: &mut Canvas,
    fonts: &mut Fonts,
    panel: &Panel,
    frame: &Frame,
    style: &Style,
    face: u32,
) -> Option<Place> {
    let content = panel.content(frame);
    let rows = panel.rows(frame);
    // Rows that stick out are drawn whole on a sheet with a margin, of which only the middle is used.
    let margin = rows.iter().map(|row| row.height).fold(0.0, f64::max).ceil();
    let (left, top, width, height) = pixels(content);
    let mut sheet = vec![face; width * (height + 2 * margin as usize)];
    let mut page = Canvas { pixels: &mut sheet, width, height: height + 2 * margin as usize };
    let mut typing = None;
    for (index, row) in rows.iter().enumerate() {
        if row.y + row.height <= content.y || row.y >= content.y + content.height {
            continue;
        }
        let moved = |rect: Rect| Rect { x: rect.x - left as f64, y: rect.y - top as f64 + margin, ..rect };
        let parts = panel.parts(index, *row, frame).into_iter().map(|(part, rect)| (part, moved(rect))).collect();
        typing = item(&mut page, fonts, panel, index, moved(*row), parts, frame, style).or(typing);
    }
    for row in 0..height.min(canvas.height.saturating_sub(top)) {
        let from = (row + margin as usize) * width;
        let to = (top + row) * canvas.width + left;
        let width = width.min(canvas.width - left);
        canvas.pixels[to..to + width].copy_from_slice(&sheet[from..from + width]);
    }
    typing.map(|(x, y, height)| (x + left, (y + top).saturating_sub(margin as usize), height))
}

#[allow(clippy::too_many_arguments)]
fn item(
    canvas: &mut Canvas,
    fonts: &mut Fonts,
    panel: &Panel,
    index: usize,
    row: Rect,
    parts: Vec<(Part, Rect)>,
    frame: &Frame,
    style: &Style,
) -> Option<Place> {
    let item = &panel.items[index];
    let theme = style.theme;
    let scale = frame.scale;
    let x = (row.x + 16.0 * scale) as usize;
    let first = Rect { y: row.y + 4.0 * scale, height: 26.0 * scale, ..row };
    let mut note_y = first.y + first.height + 2.0 * scale;
    match item.control {
        Control::Heading => {
            let y = (row.y + row.height - 8.0 * scale) as usize - fonts.cell_height;
            canvas.text(fonts, x, y, &item.label, theme.cursor);
        }
        Control::Help => note_y = row.y + 4.0 * scale,
        _ => {
            let limit = (row.width * 0.47 - 20.0 * scale) as usize;
            let y = (first.y + (first.height - fonts.cell_height as f64) / 2.0) as usize;
            let label = fonts.fit(&item.label, limit);
            canvas.text(fonts, x, y, &label, theme.foreground);
        }
    }
    if !item.note.is_empty() {
        for (at, text) in panel.note_lines(item, frame).iter().enumerate() {
            canvas.text(fonts, x, note_y as usize + at * fonts.cell_height, text, theme.muted(150));
        }
    }
    let mut typing = None;
    for (part, rect) in parts {
        let (x, y, width, height) = pixels(rect);
        match part {
            Part::Button(_, at) => {
                boxed(canvas, fonts, rect, &item.buttons[at].0, true, style.face(part), theme.foreground);
            }
            Part::Less(_) => boxed(canvas, fonts, rect, "-", true, style.face(part), theme.foreground),
            Part::More(_) => boxed(canvas, fonts, rect, "+", true, style.face(part), theme.foreground),
            Part::Reset(_) => {
                let strength = if style.is_over(part) { 255 } else { 150 };
                icon(canvas, fonts, rect, '\u{e7a7}', theme.muted(strength));
            }
            Part::Swatch(_) => {
                canvas.rect(x, y, width, height, item.color().unwrap_or_default());
                canvas.outline(x, y, width, height, scale.ceil() as usize, theme.muted(100));
            }
            Part::Control(_) => typing = control(canvas, fonts, panel, item, index, rect, scale, style),
            _ => (),
        }
    }
    typing
}

#[allow(clippy::too_many_arguments)]
fn control(
    canvas: &mut Canvas,
    fonts: &mut Fonts,
    panel: &Panel,
    item: &Item,
    index: usize,
    rect: Rect,
    scale: f64,
    style: &Style,
) -> Option<Place> {
    let theme = style.theme;
    let face = style.face(Part::Control(index));
    let (x, y, width, height) = pixels(rect);
    let line = scale.ceil() as usize;
    match &item.control {
        Control::Toggle(on) => {
            let (top, tall) = (y + height / 6, height * 2 / 3);
            canvas.rect(x, top, width, tall, if *on { theme.cursor } else { theme.muted(60) });
            let knob = tall - 4 * line;
            let left = if *on { x + width - knob - 2 * line } else { x + 2 * line };
            canvas.rect(left, top + 2 * line, knob, knob, if *on { theme.background } else { theme.muted(200) });
        }
        Control::Choice { options, selected } => {
            let label = selected.map_or("", |at| options[at].0.as_str());
            let arrow = Rect { x: rect.x + rect.width - rect.height, width: rect.height, ..rect };
            canvas.rect(x, y, width, height, face);
            let text = Rect { width: rect.width - rect.height, ..rect };
            boxed(canvas, fonts, text, label, false, face, theme.foreground);
            icon(canvas, fonts, arrow, '\u{e70d}', theme.muted(180));
        }
        Control::Shortcut(value) => {
            let recording = panel.recording == Some(index);
            let (text, strength) = match (recording, value.is_empty()) {
                (true, _) => (tr(["Press the shortcut", "단축키를 누르세요"]), 180),
                (_, true) => (tr(["None", "없음"]), 120),
                _ => (value.as_str(), 255),
            };
            boxed(canvas, fonts, rect, text, false, face, theme.muted(strength));
            if recording {
                canvas.outline(x, y, width, height, line, theme.cursor);
            }
        }
        Control::Text { placeholder, kind, .. } => {
            if let Some(editing) = panel.editing.as_ref().filter(|editing| editing.item == index) {
                canvas.rect(x, y, width, height, theme.background);
                let border = if editing.invalid { INVALID } else { theme.cursor };
                canvas.outline(x, y, width, height, line, border);
                let gap = height / 3;
                let place = (x + gap, y + (height - fonts.cell_height) / 2);
                let limit = width.saturating_sub(2 * gap);
                let preedit = if panel.focused { style.preedit } else { "" };
                return Some(field(canvas, fonts, place, limit, &editing.input, preedit, theme, scale));
            }
            let text = panel.shown_text(item);
            let empty = text.is_empty() && !matches!(kind, TextKind::Name(_));
            let (text, strength) = if empty { (*placeholder, 120) } else { (text, 255) };
            boxed(canvas, fonts, rect, text, false, face, theme.muted(strength));
        }
        _ => (),
    }
    None
}
