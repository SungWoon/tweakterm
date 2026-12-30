//! Drawing into a window buffer of 0RGB pixels.
use crate::font::Fonts;
use crate::theme::blend;

pub struct Canvas<'a> {
    pub pixels: &'a mut [u32],
    pub width: usize,
    pub height: usize,
}

impl Canvas<'_> {
    pub fn rect(&mut self, x: usize, y: usize, width: usize, height: usize, color: u32) {
        let right = (x + width).min(self.width);
        for row in y..(y + height).min(self.height) {
            if x < right {
                self.pixels[row * self.width + x..row * self.width + right].fill(color);
            }
        }
    }

    pub fn character(&mut self, fonts: &mut Fonts, x: usize, y: usize, character: char, bold: bool, color: u32) {
        if character == ' ' || self.block(fonts, x, y, character, color) {
            return;
        }
        let baseline = y as i32 + fonts.baseline;
        let Some(image) = fonts.glyph(character, bold) else { return };
        let place = image.placement;
        if image.data.len() != (place.width * place.height) as usize {
            return;
        }
        for (index, alpha) in image.data.iter().enumerate().filter(|(_, alpha)| **alpha > 0) {
            let px = x as i32 + place.left + (index as u32 % place.width) as i32;
            let py = baseline - place.top + (index as u32 / place.width) as i32;
            if (0..self.width as i32).contains(&px) && (0..self.height as i32).contains(&py) {
                let pixel = &mut self.pixels[py as usize * self.width + px as usize];
                *pixel = blend(*pixel, color, *alpha);
            }
        }
    }

    /// Lines and blocks are drawn by hand: font glyphs leave gaps between rows.
    fn block(&mut self, fonts: &Fonts, x: usize, y: usize, character: char, color: u32) -> bool {
        let (w, h) = (fonts.cell_width, fonts.cell_height);
        let eighth = |size: usize, count: u32| (size * count as usize + 4) / 8;
        match character {
            '▀' => self.rect(x, y, w, eighth(h, 4), color),
            '▁'..='█' => {
                let part = eighth(h, character as u32 - '▁' as u32 + 1);
                self.rect(x, y + h - part, w, part, color);
            }
            '▉'..='▏' => self.rect(x, y, eighth(w, 7 - (character as u32 - '▉' as u32)), h, color),
            '▐' => self.rect(x + eighth(w, 4), y, w - eighth(w, 4), h, color),
            _ => {
                // Left, right, up, down.
                let [left, right, up, down] = match character {
                    '─' => [true, true, false, false],
                    '│' => [false, false, true, true],
                    '┌' | '╭' => [false, true, false, true],
                    '┐' | '╮' => [true, false, false, true],
                    '└' | '╰' => [false, true, true, false],
                    '┘' | '╯' => [true, false, true, false],
                    '├' => [false, true, true, true],
                    '┤' => [true, false, true, true],
                    '┬' => [true, true, false, true],
                    '┴' => [true, true, true, false],
                    '┼' => [true, true, true, true],
                    _ => return false,
                };
                let line = (h / 16).max(1);
                let (cx, cy) = (x + (w - line) / 2, y + (h - line) / 2);
                let start = if left { x } else { cx };
                let end = if right { x + w } else { cx + line };
                if left || right {
                    self.rect(start, cy, end - start, line, color);
                }
                let start = if up { y } else { cy };
                let end = if down { y + h } else { cy + line };
                if up || down {
                    self.rect(cx, start, line, end - start, color);
                }
            }
        }
        true
    }
}
