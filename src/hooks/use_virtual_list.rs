//! useVirtualList hook.

use crate::input::types::{KeyEvent, KeyName};

/// Virtual list hook for efficient rendering of large lists.
pub struct VirtualListHook {
    pub scroll_offset: usize,
    pub total_items: usize,
    pub visible_count: usize,
}

impl VirtualListHook {
    pub fn new(total_items: usize, visible_count: usize) -> Self {
        Self {
            scroll_offset: 0,
            total_items,
            visible_count,
        }
    }

    pub fn handle_key(&mut self, event: &KeyEvent) {
        match event.name {
            KeyName::Up => {
                if self.scroll_offset > 0 {
                    self.scroll_offset -= 1;
                }
            }
            KeyName::Down => {
                if self.scroll_offset + self.visible_count < self.total_items {
                    self.scroll_offset += 1;
                }
            }
            KeyName::PageUp => {
                self.scroll_offset = self.scroll_offset.saturating_sub(self.visible_count);
            }
            KeyName::PageDown => {
                self.scroll_offset = (self.scroll_offset + self.visible_count)
                    .min(self.total_items.saturating_sub(self.visible_count));
            }
            KeyName::Home => {
                self.scroll_offset = 0;
            }
            KeyName::End => {
                self.scroll_offset = self.total_items.saturating_sub(self.visible_count);
            }
            _ => {}
        }
    }

    pub fn visible_range(&self) -> std::ops::Range<usize> {
        let end = (self.scroll_offset + self.visible_count).min(self.total_items);
        self.scroll_offset..end
    }

    pub fn scroll_to(&mut self, index: usize) {
        if index >= self.total_items {
            return;
        }
        if index < self.scroll_offset {
            self.scroll_offset = index;
        } else if index >= self.scroll_offset + self.visible_count {
            self.scroll_offset = index.saturating_sub(self.visible_count) + 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_virtual_list_scroll_down() {
        let mut hook = VirtualListHook::new(100, 10);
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
        assert_eq!(hook.scroll_offset, 1);
        assert_eq!(hook.visible_range(), 1..11);
    }

    #[test]
    fn test_virtual_list_page_down() {
        let mut hook = VirtualListHook::new(100, 10);
        let event = KeyEvent {
            name: KeyName::PageDown,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        };
        hook.handle_key(&event);
        assert_eq!(hook.scroll_offset, 10);
    }
}
