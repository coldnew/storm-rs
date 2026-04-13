//! Select behavior — keyboard-navigable select dropdown with open/close and selection.

use crate::input::types::{KeyEvent, KeyName};

/// Select behavior state and handler.
pub struct SelectBehavior {
    pub items: usize,
    pub focused_index: usize,
    pub selected_index: Option<usize>,
    pub is_open: bool,
}

impl SelectBehavior {
    pub fn new(items: usize) -> Self {
        Self {
            items,
            focused_index: 0,
            selected_index: None,
            is_open: false,
        }
    }

    pub fn open(&mut self) {
        self.is_open = true;
        self.focused_index = 0;
    }

    pub fn close(&mut self) {
        self.is_open = false;
    }

    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        match event.name {
            KeyName::Up if self.is_open && self.items > 0 => {
                if self.focused_index > 0 {
                    self.focused_index -= 1;
                }
                true
            }
            KeyName::Down if self.is_open && self.items > 0 => {
                if self.focused_index < self.items - 1 {
                    self.focused_index += 1;
                }
                true
            }
            KeyName::Enter if self.is_open => {
                self.selected_index = Some(self.focused_index);
                self.close();
                true
            }
            KeyName::Escape => {
                if self.is_open {
                    self.close();
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_select_enter_selects_and_closes() {
        let mut sb = SelectBehavior::new(3);
        sb.open();
        sb.focused_index = 1;
        sb.handle_key(&KeyEvent {
            name: KeyName::Enter,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(sb.selected_index, Some(1));
        assert!(!sb.is_open);
    }
}
