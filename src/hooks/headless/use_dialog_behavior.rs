//! Dialog behavior — keyboard-navigable dialog with close-on-escape.

use crate::input::types::{KeyEvent, KeyName};

/// Dialog behavior state and handler.
pub struct DialogBehavior {
    pub is_open: bool,
}

impl DialogBehavior {
    pub fn new(is_open: bool) -> Self {
        Self { is_open }
    }

    pub fn open(&mut self) {
        self.is_open = true;
    }

    pub fn close(&mut self) {
        self.is_open = false;
    }

    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        match event.name {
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
    fn test_dialog_escape_closes() {
        let mut db = DialogBehavior::new(true);
        assert!(db.is_open);
        db.handle_key(&KeyEvent {
            name: KeyName::Escape,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert!(!db.is_open);
    }
}
