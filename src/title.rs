//! Text read from what programs print: tab titles and the folder in the prompt.

fn is_emoji(character: char) -> bool {
    matches!(character as u32,
        0x203c | 0x2049 | 0x2139 | 0x2194..=0x2199 | 0x21a9..=0x21aa | 0x231a..=0x231b | 0x2328 | 0x2388 | 0x23cf
        | 0x23e9..=0x23f3 | 0x23f8..=0x23fa | 0x24c2 | 0x25aa..=0x25ab | 0x25b6 | 0x25c0 | 0x25fb..=0x25fe
        | 0x2600..=0x2605 | 0x2607..=0x2612 | 0x2614..=0x2685 | 0x2690..=0x2705 | 0x2708..=0x2712 | 0x2714 | 0x2716
        | 0x271d | 0x2721 | 0x2728 | 0x2733..=0x2734 | 0x2744 | 0x2747 | 0x274c | 0x274e | 0x2753..=0x2755 | 0x2757
        | 0x2763..=0x2767 | 0x2795..=0x2797 | 0x27a1 | 0x27b0 | 0x27bf | 0x2934..=0x2935 | 0x2b05..=0x2b07
        | 0x2b1b..=0x2b1c | 0x2b50 | 0x2b55 | 0x3030 | 0x303d | 0x3297 | 0x3299 | 0x1f000..=0x1faff
        // Joiners and variation marks that belong to an emoji.
        | 0x200d | 0x20e3 | 0xfe0e | 0xfe0f | 0xe0020..=0xe007f)
}

/// Quarter circles and braille dots that programs animate in front of the title.
fn is_spinner(character: char) -> bool {
    matches!(character, '\u{25d0}'..='\u{25d3}' | '\u{2800}'..='\u{28ff}')
}

/// Claude Code puts a busy mark in front of its title and drops it when it is done or needs an answer.
#[derive(Default)]
pub struct TitleActivity {
    busy: bool,
}

impl TitleActivity {
    /// Returns true when the program behind the title has just stopped working.
    pub fn stopped(&mut self, title: &str) -> bool {
        let mut start = title.chars();
        let busy = start.next().is_some_and(is_spinner) && start.next().is_some_and(char::is_whitespace);
        std::mem::replace(&mut self.busy, busy) && !busy
    }
}

/// OSC 9 is a notification, except for "9;4;..." progress reports and other numbered ConEmu commands.
fn is_notification(data: &[u8]) -> bool {
    let digits = data.iter().take_while(|byte| byte.is_ascii_digit()).count();
    !data.is_empty() && !(digits > 0 && matches!(data.get(digits), None | Some(b';')))
}

/// Watches raw output for OSC 9, which the terminal library ignores.
#[derive(Default)]
pub struct NotificationScanner {
    /// What has arrived of a sequence that is not complete yet.
    pending: Vec<u8>,
}

impl NotificationScanner {
    const START: &[u8] = b"\x1b]9;";
    const LIMIT: usize = 1024;

    /// Returns whether a notification was completed by these bytes.
    pub fn scan(&mut self, bytes: &[u8]) -> bool {
        let mut found = false;
        for &byte in bytes {
            let at = self.pending.len();
            if at < Self::START.len() {
                if byte == Self::START[at] {
                    self.pending.push(byte);
                } else {
                    self.pending.clear();
                    if byte == Self::START[0] {
                        self.pending.push(byte);
                    }
                }
            } else if matches!(byte, 0x07 | 0x1b) {
                found |= is_notification(&self.pending[Self::START.len()..]);
                self.pending.clear();
            } else if at > Self::LIMIT {
                self.pending.clear();
            } else {
                self.pending.push(byte);
            }
        }
        found
    }
}

pub fn plain_title(title: &str) -> String {
    let words = title.replace("\u{fe0f}\u{20e3}", "\u{20e3}");
    let mut text = String::new();
    for character in words.trim_start().trim_start_matches(is_spinner).chars() {
        if character == '\u{20e3}' {
            // The digit in front belongs to the keycap.
            text.pop();
        }
        text.push(if is_emoji(character) { ' ' } else { character });
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The console reports the path of the program as the title until the program sets its own. When it
/// runs as administrator, that word comes first in the language of Windows.
pub fn is_executable_path(title: &str) -> bool {
    let title = title.split_once(": ").map_or(title, |(_, path)| path);
    let title = title.trim_end().to_ascii_lowercase();
    title.get(1..3) == Some(":\\") && title.ends_with(".exe")
}

pub fn folder_from_prompt(line: &str) -> Option<&str> {
    // A Python environment puts its name in front.
    let line = match line.strip_prefix('(').and_then(|rest| rest.split_once(") ")) {
        Some((_, rest)) => rest,
        None => line,
    };
    let (folder, _) = line.strip_prefix("PS ").unwrap_or(line).split_once('>')?;
    let mut start = folder.chars();
    let drive = start.next()?.is_ascii_alphabetic() && start.as_str().starts_with(":\\");
    drive.then_some(folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emoji_and_busy_marks_are_left_out_of_the_title() {
        for (title, plain) in [
            ("✳ Claude Code", "Claude Code"),
            ("◐ Fix bug", "Fix bug"),
            ("⠋ npm install", "npm install"),
            ("🚀 빌드 👨‍👩‍👧 서버 🇰🇷", "빌드 서버"),
            ("a 👍🏽 b ❤️", "a b"),
            ("1️⃣ first", "first"),
            ("🔥", ""),
            ("서버 #1 * 2", "서버 #1 * 2"),
            ("C++ → build ©", "C++ → build ©"),
        ] {
            assert_eq!(plain_title(title), plain);
        }
    }

    #[test]
    fn attention_is_raised_once_when_the_busy_mark_leaves_the_title() {
        let mut activity = TitleActivity::default();
        let titles = ["✳ Claude Code", "◐ Claude Code", "◑ Fix bug", "✳ Fix bug", "✳ Fix bug", "pwsh"];
        assert_eq!(titles.map(|title| activity.stopped(title)), [false, false, false, true, false, false]);
    }

    #[test]
    fn notifications_are_found_even_when_split_and_progress_is_not_one() {
        let mut scanner = NotificationScanner::default();
        assert!(!scanner.scan(b"text \x1b]9;build fin"));
        assert!(scanner.scan(b"ished\x07 more"));
        assert!(!scanner.scan(b"\x1b]9;4;1;50\x07\x1b]9;\x07\x1b]0;title\x07"));
        assert!(scanner.scan(b"\x1b]9;done\x1b\\"));
    }

    #[test]
    fn the_folder_is_read_from_common_prompts() {
        assert_eq!(folder_from_prompt("PS C:\\work> git status"), Some("C:\\work"));
        assert_eq!(folder_from_prompt("(venv) PS C:\\a b>"), Some("C:\\a b"));
        assert_eq!(folder_from_prompt("C:\\Users>dir"), Some("C:\\Users"));
        assert_eq!(folder_from_prompt("한글 > a"), None);
        assert_eq!(folder_from_prompt("a -> b"), None);
        assert!(is_executable_path("C:\\Program Files\\PowerShell\\7\\pwsh.exe"));
        assert!(is_executable_path("관리자: C:\\WINDOWS\\system32\\cmd.exe "));
        assert!(!is_executable_path("한글"));
    }
}
