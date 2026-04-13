//! Tabs behavior — keyboard-navigable tab switching.

use crate::input::types::{KeyEvent, KeyName};

/// Tabs behavior state and handler.
pub struct TabsBehavior {
    pub tabs: usize,
    pub active_index: usize,
}

impl TabsBehavior {
    pub fn new(tabs: usize) -> Self {
        Self {
            tabs,
            active_index: 0,
        }
    }

    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        if self.tabs == 0 {
            return false;
        }
        match event.name {
            KeyName::Left => {
                if self.active_index > 0 {
                    self.active_index -= 1;
                } else {
                    self.active_index = self.tabs - 1;
                }
                true
            }
            KeyName::Right => {
                if self.active_index < self.tabs - 1 {
                    self.active_index += 1;
                } else {
                    self.active_index = 0;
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
    fn test_tabs_switch() {
        let mut tb = TabsBehavior::new(3);
        assert_eq!(tb.active_index, 0);
        tb.handle_key(&KeyEvent {
            name: KeyName::Right,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(tb.active_index, 1);
    }
}
