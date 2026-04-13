//! Tree behavior — keyboard-navigable tree with expand/collapse nodes.

use std::collections::HashSet;

use crate::input::types::{KeyEvent, KeyName};

/// Tree behavior state and handler.
pub struct TreeBehavior {
    pub expanded_nodes: HashSet<usize>,
    pub focused_index: usize,
    pub items: usize,
}

impl TreeBehavior {
    pub fn new(items: usize) -> Self {
        Self {
            expanded_nodes: HashSet::new(),
            focused_index: 0,
            items,
        }
    }

    pub fn is_expanded(&self, index: usize) -> bool {
        self.expanded_nodes.contains(&index)
    }

    pub fn toggle_expand(&mut self, index: usize) {
        if self.expanded_nodes.contains(&index) {
            self.expanded_nodes.remove(&index);
        } else {
            self.expanded_nodes.insert(index);
        }
    }

    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        if self.items == 0 {
            return false;
        }
        match event.name {
            KeyName::Enter => {
                self.toggle_expand(self.focused_index);
                true
            }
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
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tree_expand_and_navigate() {
        let mut tb = TreeBehavior::new(5);
        assert!(!tb.is_expanded(0));
        tb.handle_key(&KeyEvent {
            name: KeyName::Enter,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert!(tb.is_expanded(0));
        tb.handle_key(&KeyEvent {
            name: KeyName::Down,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(tb.focused_index, 1);
    }
}
