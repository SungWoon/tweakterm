use std::collections::HashMap;
use swash::FontRef;
use swash::scale::{Render, ScaleContext, Source, StrikeWith, image::Image};

static REGULAR: &[u8] = include_bytes!("../assets/fonts/MonoplexKR-Regular.ttf");
static BOLD: &[u8] = include_bytes!("../assets/fonts/MonoplexKR-Bold.ttf");
/// Read only once a character is missing from the bundled font.
const FALLBACKS: [&str; 3] = ["seguisym.ttf", "malgun.ttf", "msyh.ttc"];
const LINE_HEIGHT: f32 = 1.1;

pub struct Fonts {
    size: f32,
    pub cell_width: usize,
    pub cell_height: usize,
    pub baseline: i32,
    context: ScaleContext,
    fallbacks: Vec<Option<Vec<u8>>>,
    glyphs: HashMap<(char, bool), Option<Image>>,
}

fn bundled(bold: bool) -> FontRef<'static> {
    FontRef::from_index(if bold { BOLD } else { REGULAR }, 0).expect("bundled font is valid")
}

impl Fonts {
    /// `size` is in device pixels.
    pub fn new(size: f32) -> Self {
        let font = bundled(false);
        let metrics = font.metrics(&[]).scale(size);
        let advance = font.glyph_metrics(&[]).scale(size).advance_width(font.charmap().map('0'));
        let natural = metrics.ascent + metrics.descent + metrics.leading;
        let height = (natural * LINE_HEIGHT).round();
        Self {
            size,
            cell_width: advance.round().max(1.0) as usize,
            cell_height: height.max(1.0) as usize,
            baseline: ((height - metrics.ascent - metrics.descent) / 2.0 + metrics.ascent).round() as i32,
            context: ScaleContext::new(),
            fallbacks: Vec::new(),
            glyphs: HashMap::new(),
        }
    }

    pub fn glyph(&mut self, character: char, bold: bool) -> Option<&Image> {
        if !self.glyphs.contains_key(&(character, bold)) {
            let image = self.render(character, bold);
            self.glyphs.insert((character, bold), image);
        }
        self.glyphs[&(character, bold)].as_ref()
    }

    fn render(&mut self, character: char, bold: bool) -> Option<Image> {
        let font = bundled(bold);
        if font.charmap().map(character) != 0 {
            return rasterize(&mut self.context, font, character, self.size);
        }
        for (index, name) in FALLBACKS.iter().enumerate() {
            if self.fallbacks.len() == index {
                let folder = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
                self.fallbacks.push(std::fs::read(format!("{folder}\\Fonts\\{name}")).ok());
            }
            let Some(font) = self.fallbacks[index].as_deref().and_then(|data| FontRef::from_index(data, 0)) else {
                continue;
            };
            if font.charmap().map(character) != 0 {
                return rasterize(&mut self.context, font, character, self.size);
            }
        }
        rasterize(&mut self.context, bundled(bold), '\u{fffd}', self.size)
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
        let mut fonts = Fonts::new(20.0);
        let (width, height) = (fonts.cell_width as u32, fonts.cell_height as u32);
        for (character, cells) in [('g', 1), ('한', 2)] {
            let placement = fonts.glyph(character, false).unwrap().placement;
            assert!(placement.width > 0 && placement.width <= width * cells + 1, "{character}: {placement:?}");
            assert!(placement.height <= height, "{character}: {placement:?}");
        }
    }
}
