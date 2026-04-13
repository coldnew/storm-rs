//! useDragReorder hook.

/// Drag reorder hook for list reordering.
pub struct DragReorderHook {
    pub items: Vec<String>,
    pub drag_index: Option<usize>,
    pub drop_index: Option<usize>,
    pub is_dragging: bool,
}

impl DragReorderHook {
    pub fn new(items: Vec<String>) -> Self {
        Self {
            items,
            drag_index: None,
            drop_index: None,
            is_dragging: false,
        }
    }

    pub fn start_drag(&mut self, index: usize) {
        self.drag_index = Some(index);
        self.is_dragging = true;
    }

    pub fn set_drop_target(&mut self, index: usize) {
        self.drop_index = Some(index);
    }

    pub fn finish_drag(&mut self) {
        if let (Some(from), Some(to)) = (self.drag_index, self.drop_index) {
            if from != to && from < self.items.len() && to < self.items.len() {
                let item = self.items.remove(from);
                self.items.insert(to, item);
            }
        }
        self.drag_index = None;
        self.drop_index = None;
        self.is_dragging = false;
    }

    pub fn cancel_drag(&mut self) {
        self.drag_index = None;
        self.drop_index = None;
        self.is_dragging = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_drag_reorder() {
        let mut hook = DragReorderHook::new(vec!["a".into(), "b".into(), "c".into()]);
        hook.start_drag(0);
        hook.set_drop_target(2);
        hook.finish_drag();
        assert_eq!(hook.items, vec!["b", "c", "a"]);
    }
}
