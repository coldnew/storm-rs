//! Text input behavior — keyboard-navigable single-line text input.

use crate::input::types::{KeyEvent, KeyName};

/// Text input behavior state and handler.
pub struct TextInputBehavior {
    pub value: String,
    pub cursor: usize,
}

impl TextInputBehavior {
    pub fn new(value: String) -> Self {
        let cursor = value.len();
        Self { value, cursor }
    }

    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        match event.name {
            KeyName::Char(c) => {
                self.value.insert(self.cursor, c);
                self.cursor += c.len_utf8();
                true
            }
            KeyName::Backspace => {
                if self.cursor > 0 {
                    let prev = self.value[..self.cursor]
                        .char_indices()
                        .next_back()
                        .map(|(i, _)| i)
                        .unwrap_or(0);
                    self.value.drain(prev..self.cursor);
                    self.cursor = prev;
                }
                true
            }
            KeyName::Left => {
                if self.cursor > 0 {
                    self.cursor = self.value[..self.cursor]
                        .char_indices()
                        .next_back()
                        .map(|(i, _)| i)
                        .unwrap_or(0);
                }
                true
            }
            KeyName::Right => {
                if self.cursor < self.value.len() {
                    self.cursor = self.value[self.cursor..]
                        .char_indices()
                        .next()
                        .map(|(_, c)| self.cursor + c.len_utf8())
                        .unwrap_or(self.cursor);
                }
                true
            }
            KeyName::Home => {
                self.cursor = 0;
                true
            }
            KeyName::End => {
                self.cursor = self.value.len();
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_input_type_and_home() {
        let mut ti = TextInputBehavior::new("ab".into());
        ti.cursor = 2;
        ti.handle_key(&KeyEvent {
            name: KeyName::Home,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(ti.cursor, 0);
        ti.handle_key(&KeyEvent {
            name: KeyName::Char('x'),
            char: Some('x'),
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(ti.value, "xab");
    }
}
