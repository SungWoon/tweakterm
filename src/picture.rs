//! Pictures: the background image and the icons of programs.
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::rc::Rc;

use image::imageops::FilterType;
use image::{DynamicImage, RgbaImage};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits, ReleaseDC,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO, PrivateExtractIconsW};

use crate::config::Launch;
use crate::theme::blend;
use crate::win32::wide;

/// Larger pictures are shrunk once, so that a photo does not stay in memory at full size.
const LARGEST: u32 = 2560;

#[derive(Clone, Debug, PartialEq)]
struct Look {
    size: (u32, u32),
    opacity: f64,
    under: u32,
}

/// The background image, blended with the background color for the size of the window.
#[derive(Default)]
pub struct Background {
    file: String,
    picture: Option<DynamicImage>,
    drawn: Option<(Look, Vec<u32>)>,
}

impl Background {
    /// Returns an error when a newly named file cannot be read.
    pub fn load(&mut self, file: &str) -> Result<(), String> {
        if self.file == file {
            return Ok(());
        }
        *self = Self { file: file.into(), ..Self::default() };
        if file.is_empty() {
            return Ok(());
        }
        let picture = image::open(file).map_err(|error| format!("backgroundImage: {error}"))?;
        let large = picture.width() > LARGEST || picture.height() > LARGEST;
        self.picture = Some(if large { picture.thumbnail(LARGEST, LARGEST) } else { picture });
        Ok(())
    }

    /// Pixels that cover the window, or nothing without a picture.
    pub fn pixels(&mut self, size: (u32, u32), opacity: f64, under: u32) -> Option<&[u32]> {
        let look = Look { size, opacity, under };
        if self.drawn.as_ref().is_none_or(|(drawn, _)| *drawn != look) {
            let picture = self.picture.as_ref()?;
            let filled = picture.resize_to_fill(size.0, size.1, FilterType::Triangle).to_rgba8();
            let pixel = |pixel: &image::Rgba<u8>| {
                let [r, g, b, a] = pixel.0;
                blend(under, u32::from_be_bytes([0, r, g, b]), (a as f64 * opacity).round() as u8)
            };
            self.drawn = Some((look, filled.pixels().map(pixel).collect()));
        }
        self.drawn.as_ref().map(|(_, pixels)| pixels.as_slice())
    }
}

/// Icons of the profiles, by file and size.
#[derive(Default)]
pub struct Icons {
    known: HashMap<(PathBuf, u32), Option<Rc<RgbaImage>>>,
}

impl Icons {
    /// The icon named in the profile, or the one of its program.
    pub fn get(&mut self, launch: &Launch, size: u32) -> Option<Rc<RgbaImage>> {
        let file = if launch.icon.is_empty() { find_program(&launch.command)? } else { launch.icon.clone().into() };
        let read = || if is_program(&file) { program_icon(&file, size) } else { picture_icon(&file, size) };
        let icon = || read().map(Rc::new);
        self.known.entry((file.clone(), size)).or_insert_with(icon).clone()
    }
}

fn is_program(file: &Path) -> bool {
    file.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
}

pub fn find_program(command: &str) -> Option<PathBuf> {
    let path = Path::new(command);
    if path.is_absolute() {
        return Some(path.into());
    }
    let name = if is_program(path) { command.into() } else { format!("{command}.exe") };
    std::env::split_paths(&std::env::var_os("PATH")?).map(|folder| folder.join(&name)).find(|file| file.exists())
}

fn picture_icon(file: &Path, size: u32) -> Option<RgbaImage> {
    Some(image::open(file).ok()?.resize_to_fill(size, size, FilterType::Triangle).to_rgba8())
}

fn program_icon(file: &Path, size: u32) -> Option<RgbaImage> {
    let file = wide(file);
    let mut icon = null_mut();
    // SAFETY: the path ends with a zero and one handle is asked for.
    let count =
        unsafe { PrivateExtractIconsW(file.as_ptr(), 0, size as i32, size as i32, &mut icon, null_mut(), 1, 0) };
    if count == 0 || count == u32::MAX || icon.is_null() {
        return None;
    }
    let mut pixels = vec![0u8; (size * size * 4) as usize];
    // SAFETY: every handle is checked and freed, and the buffer holds size x size pixels of 4 bytes.
    let rows = unsafe {
        let mut parts: ICONINFO = std::mem::zeroed();
        let known = GetIconInfo(icon, &mut parts) != 0;
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size as i32,
            // Negative for rows from top to bottom.
            biHeight: -(size as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        let mut rows = 0;
        if known {
            let screen = GetDC(null_mut());
            let target = pixels.as_mut_ptr().cast::<c_void>();
            rows = GetDIBits(screen, parts.hbmColor, 0, size, target, &mut info, DIB_RGB_COLORS);
            ReleaseDC(null_mut(), screen);
            DeleteObject(parts.hbmColor);
            DeleteObject(parts.hbmMask);
        }
        DestroyIcon(icon);
        rows
    };
    if rows != size as i32 {
        return None;
    }
    // Old icons have no transparency of their own.
    let solid = pixels.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 0);
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
        if solid {
            pixel[3] = 255;
        }
    }
    RgbaImage::from_raw(size, size, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_covers_the_window_at_its_opacity() {
        let file = std::env::temp_dir().join(format!("tweakterm-test-{}.png", std::process::id()));
        RgbaImage::from_pixel(4, 2, image::Rgba([255, 255, 255, 255])).save(&file).unwrap();
        let mut background = Background::default();
        let loaded = background.load(file.to_str().unwrap());
        std::fs::remove_file(&file).unwrap();
        assert_eq!(loaded, Ok(()));
        assert_eq!(background.pixels((3, 5), 1.0, 0).unwrap(), [0xffffff; 15]);
        assert_eq!(background.pixels((1, 1), 0.0, 0x123456).unwrap(), [0x123456]);
        assert!(background.load("C:\\no\\such.png").is_err());
        assert_eq!(background.pixels((1, 1), 1.0, 0), None);
    }

    #[test]
    fn programs_have_icons() {
        let launch = Launch { command: "cmd.exe".into(), ..Launch::default() };
        let icon = Icons::default().get(&launch, 24).unwrap();
        assert_eq!(icon.dimensions(), (24, 24));
        assert!(icon.pixels().any(|pixel| pixel.0[3] > 0));
    }
}
