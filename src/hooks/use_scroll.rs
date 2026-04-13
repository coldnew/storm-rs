//! Scroll hook - scroll position management.

/// Scroll state.
#[derive(Debug, Clone, Default)]
pub struct ScrollState {
    pub offset: usize,
    pub max_offset: usize,
    pub view_height: usize,
    pub content_height: usize,
}

impl ScrollState {
    pub fn can_scroll_up(&self) -> bool {
        self.offset > 0
    }

    pub fn can_scroll_down(&self) -> bool {
        self.offset < self.max_offset
    }

    pub fn scroll_percentage(&self) -> f32 {
        if self.max_offset == 0 {
            0.0
        } else {
            self.offset as f32 / self.max_offset as f32
        }
    }
}

/// Scroll hook for managing scroll position.
pub struct ScrollHook {
    state: ScrollState,
}

impl ScrollHook {
    pub fn new(view_height: usize, content_height: usize) -> Self {
        let max_offset = content_height.saturating_sub(view_height);
        Self {
            state: ScrollState {
                offset: 0,
                max_offset,
                view_height,
                content_height,
            },
        }
    }

    pub fn scroll_up(&mut self, amount: usize) {
        self.state.offset = self.state.offset.saturating_sub(amount);
    }

    pub fn scroll_down(&mut self, amount: usize) {
        self.state.offset = (self.state.offset + amount).min(self.state.max_offset);
    }

    pub fn scroll_to(&mut self, offset: usize) {
        self.state.offset = offset.min(self.state.max_offset);
    }

    pub fn scroll_to_top(&mut self) {
        self.state.offset = 0;
    }

    pub fn scroll_to_bottom(&mut self) {
        self.state.offset = self.state.max_offset;
    }

    pub fn page_up(&mut self) {
        self.scroll_up(self.state.view_height);
    }

    pub fn page_down(&mut self) {
        self.scroll_down(self.state.view_height);
    }

    pub fn state(&self) -> &ScrollState {
        &self.state
    }

    pub fn update_content(&mut self, content_height: usize) {
        self.state.content_height = content_height;
        self.state.max_offset = content_height.saturating_sub(self.state.view_height);
        self.state.offset = self.state.offset.min(self.state.max_offset);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scroll_basic() {
        let mut hook = ScrollHook::new(10, 30);
        assert_eq!(hook.state().offset, 0);
        assert!(hook.state().can_scroll_down());
        assert!(!hook.state().can_scroll_up());

        hook.scroll_down(5);
        assert_eq!(hook.state().offset, 5);
        assert!(hook.state().can_scroll_up());

        hook.scroll_up(5);
        assert_eq!(hook.state().offset, 0);
    }

    #[test]
    fn test_scroll_bounds() {
        let mut hook = ScrollHook::new(10, 30);
        hook.scroll_to(100);
        assert_eq!(hook.state().offset, 20); // max_offset = 30 - 10

        hook.scroll_to_top();
        assert_eq!(hook.state().offset, 0);

        hook.scroll_to_bottom();
        assert_eq!(hook.state().offset, 20);
    }

    #[test]
    fn test_page_scroll() {
        let mut hook = ScrollHook::new(10, 50);
        hook.page_down();
        assert_eq!(hook.state().offset, 10);
        hook.page_up();
        assert_eq!(hook.state().offset, 0);
    }
}
