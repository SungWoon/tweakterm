//! The language of the texts in the app: English, or Korean where Windows is in Korean or the config asks for it.
use std::sync::atomic::{AtomicBool, Ordering};

use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

/// A text in English and in Korean.
pub type Words = [&'static str; 2];

const LANG_KOREAN: u16 = 0x12;
static KOREAN: AtomicBool = AtomicBool::new(false);

/// `setting` is `behavior.language` of the config.
pub fn choose(setting: &str) {
    // SAFETY: the call takes nothing and only reads a setting of Windows.
    let windows = unsafe { GetUserDefaultUILanguage() };
    KOREAN.store(is_korean(setting, windows), Ordering::Relaxed);
}

fn is_korean(setting: &str, windows: u16) -> bool {
    match setting {
        "ko" => true,
        "en" => false,
        // The lower ten bits hold the language, the others the country.
        _ => windows & 0x3ff == LANG_KOREAN,
    }
}

pub fn tr([english, korean]: Words) -> &'static str {
    if KOREAN.load(Ordering::Relaxed) { korean } else { english }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setting_comes_before_the_language_of_windows() {
        let (korean, american) = (0x0412, 0x0409);
        assert!(is_korean("auto", korean) && !is_korean("auto", american));
        assert!(is_korean("ko", american) && !is_korean("en", korean));
    }
}
