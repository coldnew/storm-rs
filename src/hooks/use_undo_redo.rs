//! useUndoRedo hook.

/// Undo/redo hook for state history management.
pub struct UndoRedoHook<T: Clone> {
    pub undo_stack: Vec<T>,
    pub redo_stack: Vec<T>,
    current: Option<T>,
}

impl<T: Clone> UndoRedoHook<T> {
    pub fn new() -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            current: None,
        }
    }

    pub fn push(&mut self, value: T) {
        if let Some(cur) = self.current.take() {
            self.undo_stack.push(cur);
        }
        self.current = Some(value);
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) -> Option<&T> {
        if let Some(prev) = self.undo_stack.pop() {
            if let Some(cur) = self.current.take() {
                self.redo_stack.push(cur);
            }
            self.current = Some(prev);
        }
        self.current.as_ref()
    }

    pub fn redo(&mut self) -> Option<&T> {
        if let Some(next) = self.redo_stack.pop() {
            if let Some(cur) = self.current.take() {
                self.undo_stack.push(cur);
            }
            self.current = Some(next);
        }
        self.current.as_ref()
    }

    pub fn current(&self) -> Option<&T> {
        self.current.as_ref()
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

impl<T: Clone> Default for UndoRedoHook<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_undo_redo() {
        let mut hook = UndoRedoHook::new();
        hook.push("a".to_string());
        hook.push("b".to_string());
        hook.push("c".to_string());
        assert_eq!(hook.current(), Some(&"c".to_string()));
        hook.undo();
        assert_eq!(hook.current(), Some(&"b".to_string()));
        hook.redo();
        assert_eq!(hook.current(), Some(&"c".to_string()));
    }

    #[test]
    fn test_undo_clears_redo() {
        let mut hook = UndoRedoHook::new();
        hook.push(1);
        hook.push(2);
        hook.undo();
        hook.push(3);
        assert!(!hook.can_redo());
    }
}
