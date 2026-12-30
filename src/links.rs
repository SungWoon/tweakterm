//! Finds web addresses and file names in a line of output.
use std::ops::Range;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct FoundPath {
    pub range: Range<usize>,
    pub path: String,
    pub line: u32,
    pub column: u32,
}

fn is_separator(character: char) -> bool {
    matches!(character, '/' | '\\')
}

fn is_name(character: char) -> bool {
    character.is_alphanumeric() || "_.@~+-".contains(character)
}

fn number(text: &[char], at: usize) -> Option<(u32, usize)> {
    let digits: String = text[at.min(text.len())..].iter().take_while(|digit| digit.is_ascii_digit()).collect();
    Some((digits.parse().ok()?, at + digits.len()))
}

/// Reads ":12", ":12:3", "(12)" or "(12,3)". Returns line, column and where it ends.
fn position(text: &[char], at: usize) -> Option<(u32, u32, usize)> {
    let open = *text.get(at)?;
    let (line, end) = number(text, at + 1)?;
    let more = |separator| text.get(end) == Some(&separator);
    match open {
        ':' => Some(match more(':').then(|| number(text, end + 1)).flatten() {
            Some((column, end)) => (line, column, end),
            None => (line, 0, end),
        }),
        '(' if more(')') => Some((line, 0, end + 1)),
        '(' if more(',') => {
            let (column, end) = number(text, end + 1)?;
            (text.get(end) == Some(&')')).then_some((line, column, end + 1))
        }
        _ => None,
    }
}

fn looks_like_path(path: &str) -> bool {
    let extension = path.rsplit_once('.').map_or("", |(_, extension)| extension);
    path.contains(is_separator)
        || (extension.len() <= 10
            && extension.starts_with(|first: char| first.is_ascii_alphabetic())
            && extension.chars().all(|character| character.is_ascii_alphanumeric()))
}

/// A web address is a link of its own, and network paths are never probed.
fn follows_address(before: &[char]) -> bool {
    let end = before.iter().rposition(|character| !is_separator(*character)).map_or(0, |at| at + 1);
    end < before.len() || (end > 1 && before[end - 1] == ':' && before[end - 2].is_ascii_alphanumeric())
}

/// Finds text that may be a file, such as "src/main/index.js:42:7" or "C:\\a.cs(12,3)".
pub fn find_paths(text: &[char]) -> Vec<FoundPath> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < text.len() {
        if !is_name(text[at]) {
            at += 1;
            continue;
        }
        let start = at;
        let drive = text[at].is_ascii_alphabetic()
            && text.get(at + 1) == Some(&':')
            && text.get(at + 2).copied().is_some_and(is_separator);
        if drive {
            at += 3;
        }
        while at < text.len()
            && (is_name(text[at]) || (is_separator(text[at]) && text.get(at + 1).copied().is_some_and(is_name)))
        {
            at += 1;
        }
        let mut end = at;
        let (mut line, mut column) = (0, 0);
        if let Some(position) = position(text, at) {
            (line, column, at) = position;
        } else {
            while end > start && text[end - 1] == '.' {
                end -= 1;
            }
        }
        let path: String = text[start..end].iter().collect();
        if !follows_address(&text[..start]) && looks_like_path(&path) {
            found.push(FoundPath { range: start..if line > 0 { at } else { end }, path, line, column });
        }
    }
    found
}

pub fn find_urls(text: &[char]) -> Vec<(Range<usize>, String)> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let begins = |scheme: &str| text[at..].iter().copied().take(scheme.len()).eq(scheme.chars());
        if !(begins("http://") || begins("https://")) {
            at += 1;
            continue;
        }
        let start = at;
        while at < text.len() && !text[at].is_whitespace() && !"\"'<>`│|".contains(text[at]) {
            at += 1;
        }
        let mut end = at;
        while end > start {
            let last = text[end - 1];
            let opened = |open| text[start..end].iter().filter(|character| **character == open).count();
            let unmatched = match last {
                ')' => opened('(') < opened(')'),
                ']' => opened('[') < opened(']'),
                _ => ".,;:!?".contains(last),
            };
            if !unmatched {
                break;
            }
            end -= 1;
        }
        found.push((start..end, text[start..end].iter().collect()));
    }
    found
}

/// The file on a local drive, if there is one. Probing a network path would send the user's
/// credentials to a server named by terminal output.
pub fn existing_file(folder: &str, path: &str) -> Option<PathBuf> {
    let file = std::path::absolute(Path::new(folder).join(path)).ok()?;
    let text = file.to_str()?;
    let local = text.starts_with(|first: char| first.is_ascii_alphabetic()) && text.get(1..3) == Some(":\\");
    (local && file.exists()).then_some(file)
}

/// Path in an address such as "file:///C:/a%20b.txt"; addresses that name a server give none.
pub fn path_of_file_address(address: &str) -> Option<String> {
    let escaped = address.get(8..).filter(|_| address[..8].eq_ignore_ascii_case("file:///"))?.as_bytes();
    let mut path = Vec::new();
    let mut at = 0;
    while at < escaped.len() {
        let code = escaped.get(at + 1..at + 3).and_then(|code| std::str::from_utf8(code).ok());
        match code.filter(|_| escaped[at] == b'%').and_then(|code| u8::from_str_radix(code, 16).ok()) {
            Some(byte) => {
                path.push(byte);
                at += 3;
            }
            None => {
                path.push(escaped[at]);
                at += 1;
            }
        }
    }
    String::from_utf8(path).ok()
}

/// Address that opens a file in VS Code. Files are never run, because output may name any program.
pub fn editor_address(file: &Path, line: u32, column: u32) -> String {
    let mut address = String::from("vscode://file/");
    for byte in file.to_string_lossy().replace('\\', "/").bytes() {
        if byte.is_ascii_alphanumeric() || b"/:-_.~+@".contains(&byte) {
            address.push(byte as char);
        } else {
            address.push_str(&format!("%{byte:02X}"));
        }
    }
    if line > 0 {
        address.push_str(&format!(":{line}:{}", column.max(1)));
    }
    address
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(text: &str) -> Vec<(String, u32, u32)> {
        let text: Vec<char> = text.chars().collect();
        find_paths(&text).into_iter().map(|found| (found.path, found.line, found.column)).collect()
    }

    #[test]
    fn paths_are_found_with_their_position() {
        assert_eq!(paths("at src/main/index.js:42:7 failed"), [("src/main/index.js".into(), 42, 7)]);
        assert_eq!(paths("C:\\work\\a.cs(12,3): error"), [("C:\\work\\a.cs".into(), 12, 3)]);
        assert_eq!(
            paths("README.md 를 고치고 문서/설명서.md."),
            [("README.md".into(), 0, 0), ("문서/설명서.md".into(), 0, 0)]
        );
        let text: Vec<char> = "see ./a/b.py:9, ok".chars().collect();
        assert_eq!(text[find_paths(&text)[0].range.clone()].iter().collect::<String>(), "./a/b.py:9");
    }

    #[test]
    fn urls_network_paths_and_plain_words_are_not_files() {
        for text in ["https://example.com/a/b.html", "\\\\server\\share\\a.txt //server/a.txt", "hello world 1.5 12:30"]
        {
            assert_eq!(paths(text), []);
        }
        assert_eq!(existing_file("\\\\server\\share", "a.txt"), None);
    }

    #[test]
    fn addresses_end_before_punctuation() {
        let text: Vec<char> = "(see https://a.com/x_(y)?q=1). http://b.kr, end".chars().collect();
        let found: Vec<_> = find_urls(&text).into_iter().map(|(_, address)| address).collect();
        assert_eq!(found, ["https://a.com/x_(y)?q=1", "http://b.kr"]);
    }

    #[test]
    fn file_addresses_give_local_paths_only() {
        assert_eq!(path_of_file_address("file:///C:/a%20b/%ED%95%9C.txt").as_deref(), Some("C:/a b/한.txt"));
        assert_eq!(path_of_file_address("file://server/a.txt"), None);
        assert_eq!(path_of_file_address("file"), None);
    }

    #[test]
    fn file_names_are_escaped_for_the_editor() {
        let address = editor_address(Path::new("C:\\a b\\#1?.txt"), 3, 0);
        assert_eq!(address, "vscode://file/C:/a%20b/%231%3F.txt:3:1");
    }
}
