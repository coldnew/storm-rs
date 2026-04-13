//! useMultiSelect hook.

/// Multi-select hook for managing multiple selections.
pub struct MultiSelectHook {
    pub items: Vec<String>,
    pub selected: Vec<bool>,
    pub cursor: usize,
}

impl MultiSelectHook {
    pub fn new(items: Vec<String>) -> Self {
        let len = items.len();
        Self {
            items,
            selected: vec![false; len],
            cursor: 0,
        }
    }

    pub fn toggle(&mut self, index: usize) {
        if index < self.selected.len() {
            self.selected[index] = !self.selected[index];
        }
    }

    pub fn select(&mut self, index: usize) {
        if index < self.selected.len() {
            self.selected[index] = true;
        }
    }

    pub fn deselect(&mut self, index: usize) {
        if index < self.selected.len() {
            self.selected[index] = false;
        }
    }

    pub fn select_all(&mut self) {
        for s in &mut self.selected {
            *s = true;
        }
    }

    pub fn deselect_all(&mut self) {
        for s in &mut self.selected {
            *s = false;
        }
    }

    pub fn cursor_next(&mut self) {
        if !self.items.is_empty() {
            self.cursor = (self.cursor + 1) % self.items.len();
        }
    }

    pub fn cursor_prev(&mut self) {
        if !self.items.is_empty() {
            self.cursor = (self.cursor + self.items.len() - 1) % self.items.len();
        }
    }

    pub fn selected_items(&self) -> Vec<&str> {
        self.items
            .iter()
            .zip(self.selected.iter())
            .filter(|(_, s)| **s)
            .map(|(item, _)| item.as_str())
            .collect()
    }

    pub fn is_selected(&self, index: usize) -> bool {
        self.selected.get(index).copied().unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multi_select_toggle() {
        let mut hook = MultiSelectHook::new(vec!["a".into(), "b".into(), "c".into()]);
        hook.toggle(1);
        assert_eq!(hook.selected_items(), vec!["b"]);
        hook.toggle(1);
        assert!(hook.selected_items().is_empty());
    }

    #[test]
    fn test_multi_select_all() {
        let mut hook = MultiSelectHook::new(vec!["a".into(), "b".into()]);
        hook.select_all();
        assert_eq!(hook.selected_items().len(), 2);
    }
}
