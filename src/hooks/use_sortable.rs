//! useSortable hook.

use crate::input::types::{KeyEvent, KeyName};

/// Sortable hook for keyboard-driven list reordering.
pub struct SortableHook {
    pub items: Vec<usize>,
    pub selected_index: usize,
}

impl SortableHook {
    pub fn new(items: Vec<usize>) -> Self {
        Self {
            items,
            selected_index: 0,
        }
    }

    pub fn handle_key(&mut self, event: &KeyEvent) {
        match event.name {
            KeyName::Up => {
                if self.selected_index > 0 {
                    self.items
                        .swap(self.selected_index, self.selected_index - 1);
                    self.selected_index -= 1;
                }
            }
            KeyName::Down => {
                if self.selected_index + 1 < self.items.len() {
                    self.items
                        .swap(self.selected_index, self.selected_index + 1);
                    self.selected_index += 1;
                }
            }
            _ => {}
        }
    }

    pub fn current(&self) -> Option<&usize> {
        self.items.get(self.selected_index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sortable_move_up() {
        let mut hook = SortableHook::new(vec![3, 1, 2]);
        hook.selected_index = 2;
        let event = KeyEvent {
            name: KeyName::Up,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        };
        hook.handle_key(&event);
        assert_eq!(hook.items, vec![3, 2, 1]);
        assert_eq!(hook.selected_index, 1);
    }

    #[test]
    fn test_sortable_move_down() {
        let mut hook = SortableHook::new(vec![3, 1, 2]);
        let event = KeyEvent {
            name: KeyName::Down,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        };
        hook.handle_key(&event);
        assert_eq!(hook.items, vec![1, 3, 2]);
        assert_eq!(hook.selected_index, 1);
    }
}
