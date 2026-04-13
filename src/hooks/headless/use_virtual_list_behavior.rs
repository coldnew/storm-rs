//! Virtual list behavior — keyboard-navigable virtualized list with scroll.

use crate::input::types::{KeyEvent, KeyName};

/// Virtual list behavior state and handler.
pub struct VirtualListBehavior {
    pub scroll_offset: usize,
    pub total_items: usize,
    pub visible_count: usize,
}

impl VirtualListBehavior {
    pub fn new(total_items: usize, visible_count: usize) -> Self {
        Self {
            scroll_offset: 0,
            total_items,
            visible_count,
        }
    }

    pub fn max_scroll(&self) -> usize {
        self.total_items.saturating_sub(self.visible_count)
    }

    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        match event.name {
            KeyName::Up => {
                if self.scroll_offset > 0 {
                    self.scroll_offset -= 1;
                }
                true
            }
            KeyName::Down => {
                if self.scroll_offset < self.max_scroll() {
                    self.scroll_offset += 1;
                }
                true
            }
            KeyName::PageUp => {
                let shift = self.visible_count.min(self.scroll_offset);
                self.scroll_offset -= shift;
                true
            }
            KeyName::PageDown => {
                let shift = self
                    .visible_count
                    .min(self.max_scroll() - self.scroll_offset);
                self.scroll_offset += shift;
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
    fn test_virtual_list_scroll() {
        let mut vl = VirtualListBehavior::new(100, 10);
        assert_eq!(vl.scroll_offset, 0);
        vl.handle_key(&KeyEvent {
            name: KeyName::PageDown,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(vl.scroll_offset, 10);
        vl.handle_key(&KeyEvent {
            name: KeyName::Up,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(vl.scroll_offset, 9);
    }
}
