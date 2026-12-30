//! Turns characters into pictures, from bundled and installed fonts.
use std::cell::OnceCell;
use std::collections::HashMap;
use std::path::PathBuf;

use swash::FontRef;
use swash::scale::{Render, ScaleContext, Source, StrikeWith, image::Image};

use crate::canvas::cells;
use crate::win32::installed_fonts;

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
const EMOJI: &str = "seguiemj.ttf";
/// Files for characters that no font in the list has.
const FALLBACKS: [&str; 4] = ["seguisym.ttf", EMOJI, "malgun.ttf", "msyh.ttc"];
/// Size of the title bar symbols relative to the text next to them.
const ICON_SCALE: f32 = 10.0 / 12.0;
const ICONS: [&str; 2] = ["SegoeIcons.ttf", "segmdl2.ttf"];
const WEIGHT: u32 = u32::from_be_bytes(*b"wght");

/// A font file, read once it is needed.
enum Data {
    Bundled(&'static [u8]),
    File { path: PathBuf, index: usize, bytes: OnceCell<Option<Vec<u8>>> },
}

impl Data {
    fn file(path: PathBuf, index: usize) -> Self {
        Self::File { path, index, bytes: OnceCell::new() }
    }

    fn system(name: &str) -> Self {
        Self::file(fonts_folder().join(name), 0)
    }

    fn open(&self) -> Option<FontRef<'_>> {
        match self {
            Self::Bundled(bytes) => FontRef::from_index(bytes, 0),
            Self::File { path, index, bytes } => {
                FontRef::from_index(bytes.get_or_init(|| std::fs::read(path).ok()).as_deref()?, *index)
            }
        }
    }
}

struct Face {
    regular: Data,
    bold: Option<Data>,
}

fn fonts_folder() -> PathBuf {
    std::env::var_os("WINDIR").map_or_else(|| "C:\\Windows".into(), PathBuf::from).join("Fonts")
}

/// Finds "Name", "Name Regular" or "Name Bold" among entries such as "Gulim & GulimChe (TrueType)".
fn find_entry(entries: &[(String, String)], name: &str) -> Option<(PathBuf, usize)> {
    entries.iter().find_map(|(title, file)| {
        let title = title.rsplit_once(" (").map_or(title.as_str(), |(title, _)| title);
        let index = title.split(" & ").position(|part| part.trim().eq_ignore_ascii_case(name))?;
        // Joining keeps the file as it is when it has a folder of its own.
        Some((fonts_folder().join(file), index))
    })
}

fn find_face(name: &str, entries: &[(String, String)]) -> Option<Face> {
    let bundled = |family: &Family| Face { regular: Data::Bundled(family[0]), bold: Some(Data::Bundled(family[1])) };
    match name.to_ascii_lowercase().as_str() {
        "monoplex kr" => return Some(bundled(&MONOPLEX)),
        "d2coding" => return Some(bundled(&D2CODING)),
        _ => (),
    }
    let (path, index) = find_entry(entries, name).or_else(|| find_entry(entries, &format!("{name} Regular")))?;
    let bold = find_entry(entries, &format!("{name} Bold")).map(|(path, index)| Data::file(path, index));
    let face = Face { regular: Data::file(path, index), bold };
    face.regular.open().is_some().then_some(face)
}

fn names(list: &str) -> impl Iterator<Item = &str> {
    list.split(',').map(|name| name.trim().trim_matches(['"', '\''])).filter(|name| !name.is_empty())
}

/// Whether the first font in the list can be used.
pub fn is_available(list: &str) -> bool {
    names(list).next().is_some_and(|name| find_face(name, &installed_fonts()).is_some())
}

fn is_color(character: char) -> bool {
    matches!(character as u32, 0x1f000..=0x1faff)
        || (cells(character) == 2 && matches!(character as u32, 0x2300..=0x2bff))
}

pub struct Fonts {
    /// The fonts of the list, best first.
    faces: Vec<Face>,
    fallbacks: Vec<Data>,
    icons: Vec<Data>,
    size: f32,
    pub cell_width: usize,
    pub cell_height: usize,
    pub baseline: i32,
    context: ScaleContext,
    glyphs: HashMap<(char, bool), Option<Image>>,
}

impl Fonts {
    /// `size` is in device pixels.
    pub fn new(list: &str, size: f32, line_height: f32) -> Self {
        let entries = installed_fonts();
        let mut faces: Vec<Face> = names(list).filter_map(|name| find_face(name, &entries)).collect();
        faces.extend(find_face("Monoplex KR", &[]));
        let font = faces[0].regular.open().expect("fonts are opened before they are listed");
        let metrics = font.metrics(&[]).scale(size);
        let advance = font.glyph_metrics(&[]).scale(size).advance_width(font.charmap().map('0'));
        let natural = metrics.ascent + metrics.descent + metrics.leading;
        let height = (natural * line_height).round();
        Self {
            fallbacks: FALLBACKS.map(Data::system).into(),
            icons: Vec::new(),
            size,
            cell_width: advance.round().max(1.0) as usize,
            cell_height: height.max(1.0) as usize,
            baseline: ((height - metrics.ascent - metrics.descent) / 2.0 + metrics.ascent).round() as i32,
            context: ScaleContext::new(),
            glyphs: HashMap::new(),
            faces,
        }
    }

    /// Adds the symbols of the Windows title bar buttons, which only exist in the icon font.
    pub fn with_icons(mut self) -> Self {
        self.icons = ICONS.map(Data::system).into();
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
        let has = |data: &&Data| data.open().is_some_and(|font| font.charmap().map(character) != 0);
        if let Some(icon) = self.icons.iter().find(has).filter(|_| ('\u{e000}'..='\u{f8ff}').contains(&character)) {
            return rasterize(&mut self.context, icon.open()?, character, self.size * ICON_SCALE, false);
        }
        if is_color(character)
            && let Some(font) = self.fallbacks[1..2].iter().find(has).and_then(Data::open)
        {
            // Color symbols are wider than two cells of most fonts.
            let advance = font.glyph_metrics(&[]).scale(self.size).advance_width(font.charmap().map(character));
            let size = self.size * (2.0 * self.cell_width as f32 / advance.max(1.0)).min(1.0);
            return rasterize(&mut self.context, font, character, size, false);
        }
        for face in &self.faces {
            if let Some(data) = face.bold.as_ref().filter(|_| bold).filter(has) {
                return rasterize(&mut self.context, data.open()?, character, self.size, false);
            }
            if has(&&face.regular) {
                return rasterize(&mut self.context, face.regular.open()?, character, self.size, bold);
            }
        }
        match self.fallbacks.iter().find(has) {
            Some(data) => rasterize(&mut self.context, data.open()?, character, self.size, bold),
            None if character == MISSING => None,
            None => self.render(MISSING, bold),
        }
    }
}

const MISSING: char = '\u{fffd}';

/// `thicken` makes a font bold that has no bold file of its own.
fn rasterize(context: &mut ScaleContext, font: FontRef, character: char, size: f32, thicken: bool) -> Option<Image> {
    let varies = font.variations().any(|axis| axis.tag() == WEIGHT);
    let builder = context.builder(font).size(size).hint(true);
    // The context remembers the axes of the glyph before, so every one of them is set again.
    let axes = font.variations().map(|axis| {
        let value = if thicken && axis.tag() == WEIGHT { 700.0 } else { axis.default_value() };
        swash::Setting { tag: axis.tag(), value }
    });
    let builder = if varies { builder.variations(axes) } else { builder.normalized_coords([0i16; 0]) };
    let sources = [
        Source::ColorOutline(0),
        Source::ColorBitmap(StrikeWith::BestFit),
        Source::Outline,
        Source::Bitmap(StrikeWith::BestFit),
    ];
    Render::new(&sources)
        .embolden(if thicken && !varies { size / 40.0 } else { 0.0 })
        .render(&mut builder.build(), font.charmap().map(character))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hangul_and_latin_have_glyphs_that_fit_their_cells() {
        for name in ["Monoplex KR", "Gone, 'D2Coding', Monoplex KR", "Consolas"] {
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

    #[test]
    fn installed_fonts_are_found_by_name() {
        let entries = [("Gulim & GulimChe (TrueType)", "gulim.ttc"), ("My Font Regular (OpenType)", "D:\\my.otf")]
            .map(|(title, file)| (title.into(), file.into()));
        assert_eq!(find_entry(&entries, "gulimche"), Some((fonts_folder().join("gulim.ttc"), 1)));
        assert_eq!(find_entry(&entries, "My Font Regular"), Some(("D:\\my.otf".into(), 0)));
        assert!(is_available("\"Consolas\", Gone"));
        assert!(!is_available("Gone, Consolas"));
    }

    #[test]
    fn a_bold_glyph_does_not_make_the_next_one_bold() {
        let Some(face) = find_face("Cascadia Mono", &installed_fonts()) else { return };
        let mut context = ScaleContext::new();
        let mut draw =
            |thicken| rasterize(&mut context, face.regular.open().unwrap(), 'P', 21.0, thicken).unwrap().data;
        let (regular, bold, again) = (draw(false), draw(true), draw(false));
        assert!(regular == again);
        assert!(regular != bold);
    }

    #[test]
    fn emoji_come_in_color_and_fit_two_cells() {
        use swash::scale::image::Content;
        let mut fonts = Fonts::new("Monoplex KR", 20.0, 1.1);
        let width = 2 * fonts.cell_width as u32;
        let image = fonts.glyph('🚀', false).unwrap();
        assert_eq!(image.content, Content::Color);
        assert!(image.placement.width <= width + 1, "{:?}", image.placement);
    }
}
