use alacritty_terminal::term::color::Colors;
use alacritty_terminal::vte::ansi::{Color, NamedColor, Rgb};

pub const BACKGROUND: u32 = 0x11131a;
pub const FOREGROUND: u32 = 0xd5d9e5;
pub const CURSOR: u32 = 0x8ab4ff;
pub const SELECTION: u32 = 0x33415e;

const ANSI: [u32; 16] = [
    0x1d202b, 0xf07178, 0xa5d67b, 0xf2c879, 0x7aa8ff, 0xc99bf5, 0x74d2d8, 0xc5cad8, 0x646b80, 0xff8f95, 0xbfe89a,
    0xffdc9a, 0xa0c2ff, 0xdcb8ff, 0x98e6eb, 0xf4f6fb,
];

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

/// Color of an entry in the terminal palette, including the named ones above 255.
pub fn palette(index: usize) -> u32 {
    match index {
        0..16 => ANSI[index],
        16..232 => {
            let level = |step: usize| if step == 0 { 0 } else { 55 + 40 * step as u32 };
            let cube = index - 16;
            level(cube / 36) << 16 | level(cube / 6 % 6) << 8 | level(cube % 6)
        }
        232..256 => (8 + 10 * (index as u32 - 232)) * 0x010101,
        i if i == NamedColor::Background as usize => BACKGROUND,
        i if i == NamedColor::Cursor as usize => CURSOR,
        i if (NamedColor::DimBlack as usize..=NamedColor::DimWhite as usize).contains(&i) => {
            blend(BACKGROUND, ANSI[i - NamedColor::DimBlack as usize], 160)
        }
        i if i == NamedColor::DimForeground as usize => blend(BACKGROUND, FOREGROUND, 160),
        _ => FOREGROUND,
    }
}

pub fn resolve(color: Color, overrides: &Colors) -> u32 {
    let index = match color {
        Color::Spec(rgb) => return pack(rgb),
        Color::Indexed(index) => index as usize,
        Color::Named(name) => name as usize,
    };
    overrides[index].map_or_else(|| palette(index), pack)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_color_cube_and_grays_match_xterm() {
        assert_eq!(palette(16), 0x000000);
        assert_eq!(palette(196), 0xff0000);
        assert_eq!(palette(231), 0xffffff);
        assert_eq!(palette(244), 0x808080);
    }

    #[test]
    fn blending_reaches_both_ends() {
        assert_eq!(blend(0x102030, 0xf0e0d0, 0), 0x102030);
        assert_eq!(blend(0x102030, 0xf0e0d0, 255), 0xf0e0d0);
    }
}
