//! A line of text being edited, for names, searches and settings.
use winit::keyboard::NamedKey;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextInput {
    text: String,
    /// Byte position of the caret.
    caret: usize,
    /// The whole text is selected, so typing replaces it.
    selected: bool,
}

impl TextInput {
    pub fn new(text: &str) -> Self {
        Self { text: text.into(), caret: text.len(), selected: !text.is_empty() }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn before_caret(&self) -> &str {
        &self.text[..self.caret]
    }

    pub fn is_selected(&self) -> bool {
        self.selected
    }

    pub fn select_all(&mut self) {
        self.selected = !self.text.is_empty();
        self.caret = self.text.len();
    }

    pub fn insert(&mut self, typed: &str) {
        let typed: String = typed.chars().filter(|character| !character.is_control()).collect();
        if typed.is_empty() {
            return;
        }
        self.drop_selected();
        self.text.insert_str(self.caret, &typed);
        self.caret += typed.len();
    }

    fn drop_selected(&mut self) -> bool {
        if self.selected {
            *self = Self::default();
            return true;
        }
        false
    }

    /// Returns whether the key edits text or moves the caret.
    pub fn key(&mut self, key: NamedKey) -> bool {
        let previous = self.before_caret().chars().next_back().map_or(0, char::len_utf8);
        let next = self.text[self.caret..].chars().next().map_or(0, char::len_utf8);
        match key {
            NamedKey::Backspace => {
                if !self.drop_selected() {
                    self.text.replace_range(self.caret - previous..self.caret, "");
                    self.caret -= previous;
                }
            }
            NamedKey::Delete => {
                if !self.drop_selected() {
                    self.text.replace_range(self.caret..self.caret + next, "");
                }
            }
            NamedKey::ArrowLeft => self.caret -= previous,
            NamedKey::ArrowRight => self.caret += next,
            NamedKey::Home => self.caret = 0,
            NamedKey::End => self.caret = self.text.len(),
            _ => return false,
        }
        self.selected = false;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_replaces_the_selected_text_and_edits_at_the_caret() {
        let mut input = TextInput::new("old");
        input.insert("한글");
        input.key(NamedKey::ArrowLeft);
        input.insert("a\n");
        assert_eq!((input.text(), input.before_caret()), ("한a글", "한a"));
        input.key(NamedKey::Backspace);
        input.key(NamedKey::Delete);
        assert_eq!(input.text(), "한");
        input.key(NamedKey::Home);
        input.key(NamedKey::Backspace);
        assert_eq!(input.text(), "한");
        input.select_all();
        input.key(NamedKey::Delete);
        assert_eq!(input.text(), "");
    }
}
