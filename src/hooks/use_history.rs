//! History hook - undo/redo state management.

use std::vec::Vec;

/// History state.
#[derive(Debug, Clone)]
pub struct HistoryState<T> {
    pub past: Vec<T>,
    pub present: Option<T>,
    pub future: Vec<T>,
}

impl<T: Clone> HistoryState<T> {
    pub fn new(initial: Option<T>) -> Self {
        Self {
            past: Vec::new(),
            present: initial,
            future: Vec::new(),
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
}

/// History hook for undo/redo functionality.
pub struct HistoryHook<T: Clone> {
    state: HistoryState<T>,
    max_size: usize,
}

impl<T: Clone> HistoryHook<T> {
    pub fn new(max_size: usize) -> Self {
        Self {
            state: HistoryState::new(None),
            max_size,
        }
    }

    pub fn push(&mut self, value: T) {
        if let Some(current) = self.state.present.take() {
            self.state.past.push(current);
            if self.state.past.len() > self.max_size {
                self.state.past.remove(0);
            }
        }
        self.state.present = Some(value);
        self.state.future.clear();
    }

    pub fn undo(&mut self) -> Option<T> {
        if let Some(prev) = self.state.past.pop() {
            if let Some(current) = self.state.present.take() {
                self.state.future.push(current);
            }
            self.state.present = Some(prev.clone());
            Some(prev)
        } else {
            None
        }
    }

    pub fn redo(&mut self) -> Option<T> {
        if let Some(next) = self.state.future.pop() {
            if let Some(current) = self.state.present.take() {
                self.state.past.push(current);
            }
            self.state.present = Some(next.clone());
            Some(next)
        } else {
            None
        }
    }

    pub fn current(&self) -> Option<&T> {
        self.state.present.as_ref()
    }

    pub fn state(&self) -> &HistoryState<T> {
        &self.state
    }

    pub fn clear(&mut self) {
        self.state = HistoryState::new(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_history_push() {
        let mut hook = HistoryHook::<String>::new(10);
        hook.push("a".to_string());
        hook.push("b".to_string());
        hook.push("c".to_string());

        assert_eq!(hook.current(), Some(&"c".to_string()));
        assert!(hook.state().can_undo());
        assert!(!hook.state().can_redo());
    }

    #[test]
    fn test_history_undo_redo() {
        let mut hook = HistoryHook::<i32>::new(10);
        hook.push(1);
        hook.push(2);
        hook.push(3);

        let undone = hook.undo();
        assert_eq!(undone, Some(2));
        assert_eq!(hook.current(), Some(&2));

        let redone = hook.redo();
        assert_eq!(redone, Some(3));
        assert_eq!(hook.current(), Some(&3));
    }

    #[test]
    fn test_history_max_size() {
        let mut hook = HistoryHook::<i32>::new(3);
        for i in 0..5 {
            hook.push(i);
        }
        assert_eq!(hook.state().past.len(), 3);
    }
}
