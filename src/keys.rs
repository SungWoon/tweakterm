//! Turns key presses into the bytes a terminal program expects.
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey};

/// Works on the physical key, so it holds while a Korean IME is on or has claimed the key.
pub fn control_byte(code: KeyCode) -> Option<u8> {
    use KeyCode::*;
    const LETTERS: [KeyCode; 26] = [
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR,
        KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
    ];
    match code {
        Space => Some(0),
        BracketLeft => Some(0x1b),
        Backslash => Some(0x1c),
        BracketRight => Some(0x1d),
        Slash => Some(0x1f),
        _ => LETTERS.iter().position(|letter| *letter == code).map(|index| index as u8 + 1),
    }
}

pub fn encode(
    key: &Key,
    code: Option<KeyCode>,
    text: Option<&str>,
    mods: ModifiersState,
    app_cursor: bool,
) -> Option<Vec<u8>> {
    if let Key::Named(named) = key
        && let Some(bytes) = encode_named(*named, mods, app_cursor)
    {
        return Some(bytes);
    }
    if mods.control_key() && !mods.alt_key() {
        return code.and_then(control_byte).map(|byte| vec![byte]);
    }
    let text = text.filter(|text| !text.is_empty())?;
    let mut bytes = Vec::new();
    if mods.alt_key() && !mods.control_key() {
        bytes.push(0x1b);
    }
    bytes.extend_from_slice(text.as_bytes());
    Some(bytes)
}

fn encode_named(key: NamedKey, mods: ModifiersState, app_cursor: bool) -> Option<Vec<u8>> {
    let modifier = 1 + mods.shift_key() as u8 + 2 * mods.alt_key() as u8 + 4 * mods.control_key() as u8;
    let letter = |end: char, plain: &str| match modifier {
        1 => format!("\x1b{plain}{end}"),
        _ => format!("\x1b[1;{modifier}{end}"),
    };
    let tilde = |number: u8| match modifier {
        1 => format!("\x1b[{number}~"),
        _ => format!("\x1b[{number};{modifier}~"),
    };
    let cursor = if app_cursor { "O" } else { "[" };
    let alt = if mods.alt_key() { "\x1b" } else { "" };
    let sequence = match key {
        NamedKey::Enter => format!("{alt}\r"),
        NamedKey::Backspace => format!("{alt}{}", if mods.control_key() { '\x08' } else { '\x7f' }),
        NamedKey::Tab if mods.shift_key() => "\x1b[Z".into(),
        NamedKey::Tab => "\t".into(),
        NamedKey::Escape => format!("{alt}\x1b"),
        NamedKey::ArrowUp => letter('A', cursor),
        NamedKey::ArrowDown => letter('B', cursor),
        NamedKey::ArrowRight => letter('C', cursor),
        NamedKey::ArrowLeft => letter('D', cursor),
        NamedKey::Home => letter('H', cursor),
        NamedKey::End => letter('F', cursor),
        NamedKey::Insert => tilde(2),
        NamedKey::Delete => tilde(3),
        NamedKey::PageUp => tilde(5),
        NamedKey::PageDown => tilde(6),
        NamedKey::F1 => letter('P', "O"),
        NamedKey::F2 => letter('Q', "O"),
        NamedKey::F3 => letter('R', "O"),
        NamedKey::F4 => letter('S', "O"),
        NamedKey::F5 => tilde(15),
        NamedKey::F6 => tilde(17),
        NamedKey::F7 => tilde(18),
        NamedKey::F8 => tilde(19),
        NamedKey::F9 => tilde(20),
        NamedKey::F10 => tilde(21),
        NamedKey::F11 => tilde(23),
        NamedKey::F12 => tilde(24),
        _ => return None,
    };
    Some(sequence.into_bytes())
}

/// Report of a mouse button or movement, for programs that asked for the mouse. `button` is 0 to 2 for
/// left, middle and right, 3 for none and 64 or 65 for the wheel; column and row count from 0.
pub fn mouse_report(
    button: u8,
    pressed: bool,
    moved: bool,
    mods: ModifiersState,
    (column, row): (usize, usize),
    sgr: bool,
) -> Vec<u8> {
    let extra = 8 * mods.alt_key() as u8 + 16 * mods.control_key() as u8 + 32 * moved as u8;
    if sgr {
        let end = if pressed { 'M' } else { 'm' };
        return format!("\x1b[<{};{};{}{end}", button + extra, column + 1, row + 1).into_bytes();
    }
    // The old form has no room for cells beyond 223 and does not tell which button was released.
    let cell = |at: usize| u8::try_from(at + 33).ok();
    let button = if pressed { button } else { 3 };
    match (cell(column), cell(row)) {
        (Some(column), Some(row)) => vec![0x1b, b'[', b'M', 32 + button + extra, column, row],
        _ => Vec::new(),
    }
}

/// Pasted text must not be able to end the bracketed paste and run commands.
pub fn paste(text: &str, bracketed: bool) -> Vec<u8> {
    let text = text.replace("\r\n", "\r").replace('\n', "\r");
    if bracketed { format!("\x1b[200~{}\x1b[201~", text.replace('\x1b', "")).into_bytes() } else { text.into_bytes() }
}

/// Writes the pressed keys the way the config does, once they make up a shortcut that does not get in the
/// way of typing.
pub fn shortcut_text(code: KeyCode, mods: ModifiersState) -> Option<String> {
    let name = format!("{code:?}");
    let is_modifier = ["Control", "Shift", "Alt", "Super", "Meta"].iter().any(|start| name.starts_with(start));
    let is_function = name.strip_prefix('F').is_some_and(|number| number.parse::<u8>().is_ok());
    if is_modifier || !(is_function || mods.intersects(!ModifiersState::SHIFT)) {
        return None;
    }
    let mut parts = Vec::new();
    for (modifier, name) in [
        (ModifiersState::CONTROL, "Ctrl"),
        (ModifiersState::SHIFT, "Shift"),
        (ModifiersState::ALT, "Alt"),
        (ModifiersState::SUPER, "Win"),
    ] {
        if mods.contains(modifier) {
            parts.push(name);
        }
    }
    let short = name.strip_prefix("Key").or_else(|| name.strip_prefix("Digit"));
    parts.push(short.filter(|short| short.len() == 1).unwrap_or(&name));
    Some(parts.join("+"))
}

/// A shortcut from the config, such as "Ctrl+Shift+T". Keys other than letters and digits use the
/// KeyboardEvent.code names, which winit shares.
#[derive(Clone, Debug, PartialEq)]
pub struct Shortcut {
    mods: ModifiersState,
    code: String,
}

impl Shortcut {
    pub fn parse(text: &str) -> Option<Self> {
        let mut mods = ModifiersState::empty();
        let mut code = None;
        for part in text.split('+').map(str::trim).filter(|part| !part.is_empty()) {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" => mods |= ModifiersState::CONTROL,
                "shift" => mods |= ModifiersState::SHIFT,
                "alt" => mods |= ModifiersState::ALT,
                "win" => mods |= ModifiersState::SUPER,
                key if key.len() == 1 && key.as_bytes()[0].is_ascii_alphabetic() => {
                    code = Some(format!("Key{}", key.to_ascii_uppercase()));
                }
                key if key.len() == 1 && key.as_bytes()[0].is_ascii_digit() => code = Some(format!("Digit{key}")),
                _ => code = Some(part.into()),
            }
        }
        Some(Self { mods, code: code? })
    }

    pub fn matches(&self, code: KeyCode, mods: ModifiersState) -> bool {
        self.mods == mods && self.code == format!("{code:?}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_match_exact_modifiers_and_named_keys() {
        let shortcut = Shortcut::parse("Ctrl+Shift+H").unwrap();
        assert!(shortcut.matches(KeyCode::KeyH, CTRL | ModifiersState::SHIFT));
        assert!(!shortcut.matches(KeyCode::KeyH, CTRL));
        assert!(Shortcut::parse("ctrl+Comma").unwrap().matches(KeyCode::Comma, CTRL));
        assert!(Shortcut::parse("Ctrl+1").unwrap().matches(KeyCode::Digit1, CTRL));
        assert_eq!(Shortcut::parse(""), None);
    }

    #[test]
    fn pressed_keys_are_written_as_they_are_read() {
        for text in ["Ctrl+Shift+T", "Ctrl+Comma", "Alt+1", "F11", "Ctrl+PageUp"] {
            let shortcut = Shortcut::parse(text).unwrap();
            let codes = [KeyCode::KeyT, KeyCode::Comma, KeyCode::Digit1, KeyCode::F11, KeyCode::PageUp];
            let code = codes.into_iter().find(|code| shortcut.matches(*code, shortcut.mods)).unwrap();
            assert_eq!(shortcut_text(code, shortcut.mods).as_deref(), Some(text));
        }
        assert_eq!(shortcut_text(KeyCode::KeyA, ModifiersState::SHIFT), None);
        assert_eq!(shortcut_text(KeyCode::ControlLeft, CTRL), None);
    }

    const CTRL: ModifiersState = ModifiersState::CONTROL;

    #[test]
    fn ctrl_c_works_whatever_the_ime_makes_of_the_key() {
        for key in [Key::Character("c".into()), Key::Character("ㅊ".into()), Key::Named(NamedKey::Process)] {
            assert_eq!(encode(&key, Some(KeyCode::KeyC), None, CTRL, false), Some(vec![3]));
        }
    }

    #[test]
    fn a_letter_claimed_by_the_ime_sends_nothing() {
        let process = Key::Named(NamedKey::Process);
        assert_eq!(encode(&process, Some(KeyCode::KeyC), None, ModifiersState::empty(), false), None);
    }

    #[test]
    fn arrows_follow_the_cursor_mode_and_modifiers() {
        let up = |mods, app| encode(&Key::Named(NamedKey::ArrowUp), None, None, mods, app).unwrap();
        assert_eq!(up(ModifiersState::empty(), false), b"\x1b[A");
        assert_eq!(up(ModifiersState::empty(), true), b"\x1bOA");
        assert_eq!(up(CTRL, true), b"\x1b[1;5A");
    }

    #[test]
    fn the_mouse_is_reported_in_both_forms() {
        let none = ModifiersState::empty();
        assert_eq!(mouse_report(0, true, false, none, (4, 9), true), b"\x1b[<0;5;10M");
        assert_eq!(mouse_report(2, false, false, CTRL, (0, 0), true), b"\x1b[<18;1;1m");
        assert_eq!(mouse_report(0, true, true, none, (0, 1), false), b"\x1b[M\x40\x21\x22");
        assert_eq!(mouse_report(0, true, false, none, (300, 1), false), b"");
    }

    #[test]
    fn a_paste_cannot_break_out_of_its_brackets() {
        assert_eq!(paste("a\r\nb\x1b[201~c", true), b"\x1b[200~a\rb[201~c\x1b[201~");
    }
}
