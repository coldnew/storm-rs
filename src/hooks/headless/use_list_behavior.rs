//! List behavior — keyboard-navigable list with selection.

use crate::input::types::{KeyEvent, KeyName};

/// List behavior state and handler.
pub struct ListBehavior {
    pub items: usize,
    pub focused_index: usize,
    pub selected_index: Option<usize>,
}

impl ListBehavior {
    pub fn new(items: usize) -> Self {
        Self {
            items,
            focused_index: 0,
            selected_index: None,
        }
    }

    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        if self.items == 0 {
            return false;
        }
        match event.name {
            KeyName::Up => {
                if self.focused_index > 0 {
                    self.focused_index -= 1;
                }
                true
            }
            KeyName::Down => {
                if self.focused_index < self.items - 1 {
                    self.focused_index += 1;
                }
                true
            }
            KeyName::Enter => {
                self.selected_index = Some(self.focused_index);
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
    fn test_list_navigation_and_select() {
        let mut lb = ListBehavior::new(5);
        assert_eq!(lb.focused_index, 0);
        lb.handle_key(&KeyEvent {
            name: KeyName::Down,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(lb.focused_index, 1);
        lb.handle_key(&KeyEvent {
            name: KeyName::Enter,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(lb.selected_index, Some(1));
    }
}
