use std::collections::HashMap;
use swash::FontRef;
use swash::scale::{Render, ScaleContext, Source, StrikeWith, image::Image};

/// Regular and bold data of the fonts that come with the app.
type Family = [&'static [u8]; 2];
static MONOPLEX: Family = [
    include_bytes!("../assets/fonts/monoplex-kr/MonoplexKR-Regular.ttf"),
    include_bytes!("../assets/fonts/monoplex-kr/MonoplexKR-Bold.ttf"),
];
static D2CODING: Family = [
    include_bytes!("../assets/fonts/d2coding/D2Coding-Regular.ttf"),
    include_bytes!("../assets/fonts/d2coding/D2Coding-Bold.ttf"),
];
/// Read only once a character is missing from the bundled font.
const FALLBACKS: [&str; 3] = ["seguisym.ttf", "malgun.ttf", "msyh.ttc"];
/// Size of the title bar symbols relative to the text next to them.
const ICON_SCALE: f32 = 10.0 / 12.0;
const ICONS: [&str; 2] = ["SegoeIcons.ttf", "segmdl2.ttf"];

/// Name of the first font in the list that comes with the app. Installed fonts are not used yet.
pub fn bundled_name(list: &str) -> Option<&'static str> {
    list.split(',').find_map(|name| match name.trim().trim_matches(['"', '\'']).to_ascii_lowercase().as_str() {
        "monoplex kr" => Some("Monoplex KR"),
        "d2coding" => Some("D2Coding"),
        _ => None,
    })
}

pub struct Fonts {
    family: &'static Family,
    size: f32,
    pub cell_width: usize,
    pub cell_height: usize,
    pub baseline: i32,
    context: ScaleContext,
    fallbacks: Vec<Option<Vec<u8>>>,
    icons: Option<Vec<u8>>,
    glyphs: HashMap<(char, bool), Option<Image>>,
}

fn open(data: &[u8]) -> Option<FontRef<'_>> {
    FontRef::from_index(data, 0)
}

fn read_system_font(name: &str) -> Option<Vec<u8>> {
    let folder = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    std::fs::read(format!("{folder}\\Fonts\\{name}")).ok()
}

impl Fonts {
    /// `size` is in device pixels.
    pub fn new(list: &str, size: f32, line_height: f32) -> Self {
        let family = if bundled_name(list) == Some("D2Coding") { &D2CODING } else { &MONOPLEX };
        let font = open(family[0]).expect("bundled font is valid");
        let metrics = font.metrics(&[]).scale(size);
        let advance = font.glyph_metrics(&[]).scale(size).advance_width(font.charmap().map('0'));
        let natural = metrics.ascent + metrics.descent + metrics.leading;
        let height = (natural * line_height).round();
        Self {
            family,
            size,
            cell_width: advance.round().max(1.0) as usize,
            cell_height: height.max(1.0) as usize,
            baseline: ((height - metrics.ascent - metrics.descent) / 2.0 + metrics.ascent).round() as i32,
            context: ScaleContext::new(),
            fallbacks: Vec::new(),
            icons: None,
            glyphs: HashMap::new(),
        }
    }

    /// Adds the symbols of the Windows title bar buttons, which only exist in the icon font.
    pub fn with_icons(mut self) -> Self {
        self.icons = ICONS.iter().find_map(|name| read_system_font(name));
        self
    }

    pub fn glyph(&mut self, character: char, bold: bool) -> Option<&Image> {
        if !self.glyphs.contains_key(&(character, bold)) {
            let image = self.render(character, bold);
            self.glyphs.insert((character, bold), image);
        }
        self.glyphs[&(character, bold)].as_ref()
    }

    fn render(&mut self, character: char, bold: bool) -> Option<Image> {
        if let Some(font) = self.icons.as_deref().and_then(open)
            && ('\u{e000}'..='\u{f8ff}').contains(&character)
        {
            return rasterize(&mut self.context, font, character, self.size * ICON_SCALE);
        }
        let font = open(self.family[bold as usize])?;
        if font.charmap().map(character) != 0 {
            return rasterize(&mut self.context, font, character, self.size);
        }
        for (index, name) in FALLBACKS.iter().enumerate() {
            if self.fallbacks.len() == index {
                self.fallbacks.push(read_system_font(name));
            }
            if let Some(font) = self.fallbacks[index].as_deref().and_then(open)
                && font.charmap().map(character) != 0
            {
                return rasterize(&mut self.context, font, character, self.size);
            }
        }
        rasterize(&mut self.context, font, '\u{fffd}', self.size)
    }
}

fn rasterize(context: &mut ScaleContext, font: FontRef, character: char, size: f32) -> Option<Image> {
    let mut scaler = context.builder(font).size(size).hint(true).build();
    Render::new(&[Source::Outline, Source::Bitmap(StrikeWith::BestFit)])
        .render(&mut scaler, font.charmap().map(character))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hangul_and_latin_have_glyphs_that_fit_their_cells() {
        assert_eq!(bundled_name("Gone, 'D2Coding', Monoplex KR"), Some("D2Coding"));
        for name in ["Monoplex KR", "D2Coding"] {
            check(Fonts::new(name, 20.0, 1.1));
        }
    }

    fn check(mut fonts: Fonts) {
        let (width, height) = (fonts.cell_width as u32, fonts.cell_height as u32);
        for (character, cells) in [('g', 1), ('한', 2)] {
            let placement = fonts.glyph(character, false).unwrap().placement;
            assert!(placement.width > 0 && placement.width <= width * cells + 1, "{character}: {placement:?}");
            assert!(placement.height <= height, "{character}: {placement:?}");
        }
    }
}
