//! useContextMenu hook.

/// Context menu hook for right-click menu management.
pub struct ContextMenuHook {
    pub is_open: bool,
    pub x: usize,
    pub y: usize,
    pub items: Vec<MenuItem>,
    pub selected_index: usize,
}

#[derive(Debug, Clone)]
pub struct MenuItem {
    pub label: String,
    pub disabled: bool,
}

impl MenuItem {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            disabled: false,
        }
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

impl ContextMenuHook {
    pub fn new() -> Self {
        Self {
            is_open: false,
            x: 0,
            y: 0,
            items: Vec::new(),
            selected_index: 0,
        }
    }

    pub fn with_items(mut self, items: Vec<MenuItem>) -> Self {
        self.items = items;
        self
    }

    pub fn show(&mut self, x: usize, y: usize) {
        self.is_open = true;
        self.x = x;
        self.y = y;
        self.selected_index = 0;
    }

    pub fn hide(&mut self) {
        self.is_open = false;
    }

    pub fn select_next(&mut self) {
        let enabled: Vec<_> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, i)| !i.disabled)
            .collect();
        if let Some(&(idx, _)) = enabled.first() {
            self.selected_index = idx;
        }
    }

    pub fn select_prev(&mut self) {
        let enabled: Vec<_> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, i)| !i.disabled)
            .collect();
        if let Some(&(idx, _)) = enabled.last() {
            self.selected_index = idx;
        }
    }
}

impl Default for ContextMenuHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_context_menu_show_hide() {
        let mut hook = ContextMenuHook::new();
        hook.show(10, 5);
        assert!(hook.is_open);
        hook.hide();
        assert!(!hook.is_open);
    }
}
