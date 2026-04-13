//! Menu behavior — keyboard-navigable menu with open/close and selection.

use crate::input::types::{KeyEvent, KeyName};

/// Menu behavior state and handler.
pub struct MenuBehavior {
    pub items: usize,
    pub focused_index: usize,
    pub is_open: bool,
}

impl MenuBehavior {
    pub fn new(items: usize) -> Self {
        Self {
            items,
            focused_index: 0,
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
            KeyName::Enter if self.is_open => true,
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
    fn test_menu_escape_closes() {
        let mut mb = MenuBehavior::new(3);
        mb.open();
        assert!(mb.is_open);
        mb.handle_key(&KeyEvent {
            name: KeyName::Escape,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert!(!mb.is_open);
    }
}
