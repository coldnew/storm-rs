//! Collapsible behavior — keyboard-navigable collapsible section.

use crate::input::types::{KeyEvent, KeyName};

/// Collapsible behavior state and handler.
pub struct CollapsibleBehavior {
    pub is_open: bool,
}

impl CollapsibleBehavior {
    pub fn new(is_open: bool) -> Self {
        Self { is_open }
    }

    pub fn toggle(&mut self) {
        self.is_open = !self.is_open;
    }

    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        match event.name {
            KeyName::Enter | KeyName::Space => {
                self.toggle();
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
    fn test_collapsible_toggle() {
        let mut cb = CollapsibleBehavior::new(false);
        assert!(!cb.is_open);
        cb.handle_key(&KeyEvent {
            name: KeyName::Enter,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert!(cb.is_open);
        cb.toggle();
        assert!(!cb.is_open);
    }
}
