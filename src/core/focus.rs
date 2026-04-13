//! Focus management system for terminal UI components.

use std::collections::HashMap;

/// Focus state for a component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusState {
    Unfocused,
    Focused,
    FocusWithin,
}

/// Focus management context.
#[derive(Debug)]
pub struct FocusManager {
    focused_id: Option<String>,
    focusable_ids: Vec<String>,
    focus_order: HashMap<String, usize>,
    trap_focus: bool,
    focus_stack: Vec<String>,
}

impl FocusManager {
    pub fn new() -> Self {
        Self {
            focused_id: None,
            focusable_ids: Vec::new(),
            focus_order: HashMap::new(),
            trap_focus: false,
            focus_stack: Vec::new(),
        }
    }

    pub fn register(&mut self, id: String, order: usize) {
        if !self.focusable_ids.contains(&id) {
            self.focusable_ids.push(id.clone());
        }
        self.focus_order.insert(id, order);
    }

    pub fn unregister(&mut self, id: &str) {
        self.focusable_ids.retain(|x| x != id);
        self.focus_order.remove(id);
        if self.focused_id.as_deref() == Some(id) {
            self.focused_id = None;
        }
    }

    pub fn focus(&mut self, id: &str) -> bool {
        if !self.focusable_ids.iter().any(|x| x == id) {
            return false;
        }
        if let Some(current) = &self.focused_id {
            self.focus_stack.push(current.clone());
        }
        self.focused_id = Some(id.to_string());
        true
    }

    pub fn blur(&mut self) {
        if let Some(current) = self.focused_id.take() {
            self.focus_stack.push(current);
        }
    }

    pub fn focus_next(&mut self) -> Option<String> {
        if self.focusable_ids.is_empty() {
            return None;
        }
        let current_idx = self
            .focused_id
            .as_ref()
            .and_then(|id| self.focusable_ids.iter().position(|x| x == id));

        let next_idx = match current_idx {
            Some(idx) if idx + 1 < self.focusable_ids.len() => idx + 1,
            _ => 0,
        };

        let next_id = self.focusable_ids[next_idx].clone();
        self.focus(&next_id);
        Some(next_id)
    }

    pub fn focus_prev(&mut self) -> Option<String> {
        if self.focusable_ids.is_empty() {
            return None;
        }
        let current_idx = self
            .focused_id
            .as_ref()
            .and_then(|id| self.focusable_ids.iter().position(|x| x == id));

        let prev_idx = match current_idx {
            Some(idx) if idx > 0 => idx - 1,
            _ => self.focusable_ids.len() - 1,
        };

        let prev_id = self.focusable_ids[prev_idx].clone();
        self.focus(&prev_id);
        Some(prev_id)
    }

    pub fn focus_first(&mut self) -> Option<String> {
        if self.focusable_ids.is_empty() {
            return None;
        }
        let first_id = self.focusable_ids[0].clone();
        self.focus(&first_id);
        Some(first_id)
    }

    pub fn focus_last(&mut self) -> Option<String> {
        if self.focusable_ids.is_empty() {
            return None;
        }
        let last_id = self.focusable_ids.last().unwrap().clone();
        self.focus(&last_id);
        Some(last_id)
    }

    pub fn focused_id(&self) -> Option<&str> {
        self.focused_id.as_deref()
    }

    pub fn is_focused(&self, id: &str) -> bool {
        self.focused_id.as_deref() == Some(id)
    }

    pub fn push_trap(&mut self) {
        self.trap_focus = true;
        if let Some(id) = &self.focused_id {
            self.focus_stack.push(id.clone());
        }
    }

    pub fn pop_trap(&mut self) -> Option<String> {
        self.trap_focus = false;
        if let Some(id) = self.focus_stack.pop() {
            self.focused_id = Some(id.clone());
            Some(id)
        } else {
            None
        }
    }

    pub fn restore_focus(&mut self) -> Option<String> {
        if let Some(id) = self.focus_stack.pop() {
            self.focused_id = Some(id.clone());
            Some(id)
        } else {
            None
        }
    }

    pub fn clear(&mut self) {
        self.focused_id = None;
        self.focusable_ids.clear();
        self.focus_order.clear();
        self.focus_stack.clear();
        self.trap_focus = false;
    }
}

impl Default for FocusManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_focus_navigation() {
        let mut fm = FocusManager::new();
        fm.register("a".to_string(), 0);
        fm.register("b".to_string(), 1);
        fm.register("c".to_string(), 2);

        fm.focus_first();
        assert_eq!(fm.focused_id(), Some("a"));

        fm.focus_next();
        assert_eq!(fm.focused_id(), Some("b"));

        fm.focus_next();
        assert_eq!(fm.focused_id(), Some("c"));

        // Wrap around
        fm.focus_next();
        assert_eq!(fm.focused_id(), Some("a"));
    }

    #[test]
    fn test_focus_prev() {
        let mut fm = FocusManager::new();
        fm.register("a".to_string(), 0);
        fm.register("b".to_string(), 1);

        fm.focus("b");
        fm.focus_prev();
        assert_eq!(fm.focused_id(), Some("a"));
    }

    #[test]
    fn test_focus_trap() {
        let mut fm = FocusManager::new();
        fm.register("a".to_string(), 0);
        fm.register("b".to_string(), 1);

        fm.focus("a");
        fm.push_trap();
        fm.focus("b");
        assert_eq!(fm.focused_id(), Some("b"));

        fm.pop_trap();
        assert_eq!(fm.focused_id(), Some("a"));
    }
}
