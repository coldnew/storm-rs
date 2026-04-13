//! Text area behavior — keyboard-navigable multi-line text input.

use crate::input::types::{KeyEvent, KeyName};

/// Text area behavior state and handler.
pub struct TextAreaBehavior {
    pub value: String,
    pub cursor: usize,
}

impl TextAreaBehavior {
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
            KeyName::Enter => {
                self.value.insert(self.cursor, '\n');
                self.cursor += 1;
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
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_area_type_and_newline() {
        let mut ta = TextAreaBehavior::new(String::new());
        ta.handle_key(&KeyEvent {
            name: KeyName::Char('a'),
            char: Some('a'),
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(ta.value, "a");
        ta.handle_key(&KeyEvent {
            name: KeyName::Enter,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(ta.value, "a\n");
    }
}
