//! useCollapsibleContent hook.

/// Collapsible content state management.
pub struct CollapsibleContentHook {
    pub is_collapsed: bool,
    pub max_visible_when_expanded: Option<usize>,
}

impl CollapsibleContentHook {
    pub fn new() -> Self {
        Self {
            is_collapsed: true,
            max_visible_when_expanded: None,
        }
    }

    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.is_collapsed = collapsed;
        self
    }

    pub fn max_visible(mut self, count: usize) -> Self {
        self.max_visible_when_expanded = Some(count);
        self
    }

    pub fn toggle(&mut self) {
        self.is_collapsed = !self.is_collapsed;
    }

    pub fn expand(&mut self) {
        self.is_collapsed = false;
    }

    pub fn collapse(&mut self) {
        self.is_collapsed = true;
    }

    pub fn visible_count(&self, total: usize) -> usize {
        if self.is_collapsed {
            total.min(3)
        } else {
            match self.max_visible_when_expanded {
                Some(max) => total.min(max),
                None => total,
            }
        }
    }
}

impl Default for CollapsibleContentHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collapsible_toggle() {
        let mut hook = CollapsibleContentHook::new();
        assert!(hook.is_collapsed);
        hook.toggle();
        assert!(!hook.is_collapsed);
    }

    #[test]
    fn test_visible_count_collapsed() {
        let hook = CollapsibleContentHook::new();
        assert_eq!(hook.visible_count(10), 3);
    }
}
