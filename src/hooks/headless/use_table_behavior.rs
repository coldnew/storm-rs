//! Table behavior — keyboard-navigable table with row selection.

use crate::input::types::{KeyEvent, KeyName};

/// Table behavior state and handler.
pub struct TableBehavior {
    pub selected_row: usize,
    pub rows: usize,
    pub columns: usize,
}

impl TableBehavior {
    pub fn new(rows: usize, columns: usize) -> Self {
        Self {
            selected_row: 0,
            rows,
            columns,
        }
    }

    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        if self.rows == 0 {
            return false;
        }
        match event.name {
            KeyName::Up => {
                if self.selected_row > 0 {
                    self.selected_row -= 1;
                }
                true
            }
            KeyName::Down => {
                if self.selected_row < self.rows - 1 {
                    self.selected_row += 1;
                }
                true
            }
            KeyName::Enter => true,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_table_row_navigation() {
        let mut tb = TableBehavior::new(5, 3);
        assert_eq!(tb.selected_row, 0);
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
        assert_eq!(tb.selected_row, 1);
        tb.handle_key(&KeyEvent {
            name: KeyName::Up,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(tb.selected_row, 0);
    }
}
