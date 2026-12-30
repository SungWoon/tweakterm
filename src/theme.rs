use std::collections::HashMap;

use alacritty_terminal::term::color::Colors;
use alacritty_terminal::vte::ansi::{Color, NamedColor, Rgb};

/// The colors of a scheme, of which the last 16 are the ANSI ones.
pub const SCHEME_COLORS: [&str; 20] = [
    "background",
    "foreground",
    "cursor",
    "selectionBackground",
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "white",
    "brightBlack",
    "brightRed",
    "brightGreen",
    "brightYellow",
    "brightBlue",
    "brightMagenta",
    "brightCyan",
    "brightWhite",
];

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub background: u32,
    pub foreground: u32,
    pub cursor: u32,
    pub selection: u32,
    ansi: [u32; 16],
}

fn pack(Rgb { r, g, b }: Rgb) -> u32 {
    (r as u32) << 16 | (g as u32) << 8 | b as u32
}

/// `amount` runs from 0 (all `under`) to 255 (all `over`).
pub fn blend(under: u32, over: u32, amount: u8) -> u32 {
    let amount = amount as u32;
    let channel = |shift: u32| {
        let (a, b) = (under >> shift & 255, over >> shift & 255);
        ((a * (255 - amount) + b * amount + 127) / 255) << shift
    };
    channel(16) | channel(8) | channel(0)
}

impl Theme {
    /// Takes the named colors of a color scheme.
    pub fn new(colors: &HashMap<String, u32>) -> Self {
        let color = |name: &str| colors.get(name).copied().unwrap_or(0x808080);
        let mut ansi = [0; 16];
        for (target, name) in ansi.iter_mut().zip(&SCHEME_COLORS[4..]) {
            *target = color(name);
        }
        Self {
            background: color("background"),
            foreground: color("foreground"),
            cursor: color("cursor"),
            selection: color("selectionBackground"),
            ansi,
        }
    }

    /// Foreground over background, for text and lines that should stand back.
    pub fn muted(&self, amount: u8) -> u32 {
        blend(self.background, self.foreground, amount)
    }

    /// Color of an entry in the terminal palette, including the named ones above 255.
    pub fn palette(&self, index: usize) -> u32 {
        match index {
            0..16 => self.ansi[index],
            16..232 => {
                let level = |step: usize| if step == 0 { 0 } else { 55 + 40 * step as u32 };
                let cube = index - 16;
                level(cube / 36) << 16 | level(cube / 6 % 6) << 8 | level(cube % 6)
            }
            232..256 => (8 + 10 * (index as u32 - 232)) * 0x010101,
            i if i == NamedColor::Background as usize => self.background,
            i if i == NamedColor::Cursor as usize => self.cursor,
            i if (NamedColor::DimBlack as usize..=NamedColor::DimWhite as usize).contains(&i) => {
                blend(self.background, self.ansi[i - NamedColor::DimBlack as usize], 160)
            }
            i if i == NamedColor::DimForeground as usize => self.muted(160),
            _ => self.foreground,
        }
    }

    pub fn resolve(&self, color: Color, overrides: &Colors) -> u32 {
        let index = match color {
            Color::Spec(rgb) => return pack(rgb),
            Color::Indexed(index) => index as usize,
            Color::Named(name) => name as usize,
        };
        overrides[index].map_or_else(|| self.palette(index), pack)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_color_cube_and_grays_match_xterm() {
        let theme = Theme::new(&HashMap::from([("red".into(), 0x123456)]));
        assert_eq!(theme.palette(1), 0x123456);
        assert_eq!(theme.palette(16), 0x000000);
        assert_eq!(theme.palette(196), 0xff0000);
        assert_eq!(theme.palette(231), 0xffffff);
        assert_eq!(theme.palette(244), 0x808080);
    }

    #[test]
    fn blending_reaches_both_ends() {
        assert_eq!(blend(0x102030, 0xf0e0d0, 0), 0x102030);
        assert_eq!(blend(0x102030, 0xf0e0d0, 255), 0xf0e0d0);
    }
}
