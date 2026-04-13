//! Paginator behavior — keyboard-navigable pagination.

use crate::input::types::{KeyEvent, KeyName};

/// Paginator behavior state and handler.
pub struct PaginatorBehavior {
    pub current_page: usize,
    pub total_pages: usize,
}

impl PaginatorBehavior {
    pub fn new(current_page: usize, total_pages: usize) -> Self {
        Self {
            current_page,
            total_pages,
        }
    }

    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        match event.name {
            KeyName::Left => {
                if self.current_page > 0 {
                    self.current_page -= 1;
                }
                true
            }
            KeyName::Right => {
                if self.current_page < self.total_pages.saturating_sub(1) {
                    self.current_page += 1;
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
    fn test_paginator_navigation() {
        let mut pb = PaginatorBehavior::new(0, 5);
        assert_eq!(pb.current_page, 0);
        pb.handle_key(&KeyEvent {
            name: KeyName::Right,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(pb.current_page, 1);
        pb.handle_key(&KeyEvent {
            name: KeyName::Left,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(pb.current_page, 0);
    }
}
