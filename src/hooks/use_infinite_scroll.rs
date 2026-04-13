//! useInfiniteScroll hook.

/// Infinite scroll hook for loading more data on scroll.
pub struct InfiniteScrollHook {
    pub items: Vec<String>,
    pub page: usize,
    pub has_more: bool,
    pub is_loading: bool,
    pub threshold: usize,
}

impl InfiniteScrollHook {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            page: 0,
            has_more: true,
            is_loading: false,
            threshold: 5,
        }
    }

    pub fn with_threshold(mut self, threshold: usize) -> Self {
        self.threshold = threshold.max(1);
        self
    }

    pub fn load_page(&mut self, items: Vec<String>) {
        self.items.extend(items);
        self.page += 1;
        self.is_loading = false;
    }

    pub fn no_more(&mut self) {
        self.has_more = false;
    }

    pub fn check_scroll(&mut self, visible_end: usize) -> bool {
        if !self.has_more || self.is_loading {
            return false;
        }
        if visible_end + self.threshold >= self.items.len() {
            self.is_loading = true;
            return true;
        }
        false
    }
}

impl Default for InfiniteScrollHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_infinite_scroll_triggers_load() {
        let mut hook = InfiniteScrollHook::new();
        hook.load_page(vec!["a".into(), "b".into(), "c".into()]);
        assert!(hook.check_scroll(0));
    }

    #[test]
    fn test_infinite_scroll_no_more() {
        let mut hook = InfiniteScrollHook::new();
        hook.no_more();
        assert!(!hook.check_scroll(0));
    }
}
