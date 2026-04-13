//! Data grid behavior — keyboard-navigable data grid with cell editing.

use crate::input::types::{KeyEvent, KeyName};

/// Data grid behavior state and handler.
pub struct DataGridBehavior {
    pub selected_row: usize,
    pub selected_col: usize,
    pub rows: usize,
    pub columns: usize,
    pub editing: bool,
}

impl DataGridBehavior {
    pub fn new(rows: usize, columns: usize) -> Self {
        Self {
            selected_row: 0,
            selected_col: 0,
            rows,
            columns,
            editing: false,
        }
    }

    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        match event.name {
            KeyName::Up => {
                if self.selected_row > 0 {
                    self.selected_row -= 1;
                }
                true
            }
            KeyName::Down => {
                if self.selected_row < self.rows.saturating_sub(1) {
                    self.selected_row += 1;
                }
                true
            }
            KeyName::Left => {
                if self.selected_col > 0 {
                    self.selected_col -= 1;
                }
                true
            }
            KeyName::Right => {
                if self.selected_col < self.columns.saturating_sub(1) {
                    self.selected_col += 1;
                }
                true
            }
            KeyName::Enter => {
                self.editing = !self.editing;
                true
            }
            KeyName::Escape => {
                if self.editing {
                    self.editing = false;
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
    fn test_data_grid_navigation() {
        let mut dg = DataGridBehavior::new(3, 4);
        assert_eq!(dg.selected_row, 0);
        assert_eq!(dg.selected_col, 0);
        dg.handle_key(&KeyEvent {
            name: KeyName::Down,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(dg.selected_row, 1);
        dg.handle_key(&KeyEvent {
            name: KeyName::Right,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(dg.selected_col, 1);
    }
}
