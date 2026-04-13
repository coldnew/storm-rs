//! Focus hook - manages focus state for a component.

use std::collections::HashMap;

/// Focus state.
#[derive(Debug, Clone, Default)]
pub struct FocusState {
    pub is_focused: bool,
    pub focus_id: Option<String>,
}

/// Focus hook for managing component focus.
pub struct FocusHook {
    states: HashMap<String, FocusState>,
    active_id: Option<String>,
}

impl FocusHook {
    pub fn new() -> Self {
        Self {
            states: HashMap::new(),
            active_id: None,
        }
    }

    pub fn register(&mut self, id: &str) {
        self.states.insert(id.to_string(), FocusState::default());
    }

    pub fn unregister(&mut self, id: &str) {
        self.states.remove(id);
        if self.active_id.as_deref() == Some(id) {
            self.active_id = None;
        }
    }

    pub fn focus(&mut self, id: &str) {
        // Blur previous
        if let Some(prev) = self.active_id.take() {
            if let Some(state) = self.states.get_mut(&prev) {
                state.is_focused = false;
                state.focus_id = None;
            }
        }
        if let Some(state) = self.states.get_mut(id) {
            state.is_focused = true;
            state.focus_id = Some(id.to_string());
            self.active_id = Some(id.to_string());
        }
    }

    pub fn blur(&mut self, id: &str) {
        if let Some(state) = self.states.get_mut(id) {
            state.is_focused = false;
            state.focus_id = None;
            if self.active_id.as_deref() == Some(id) {
                self.active_id = None;
            }
        }
    }

    pub fn is_focused(&self, id: &str) -> bool {
        self.states.get(id).map(|s| s.is_focused).unwrap_or(false)
    }

    pub fn active_id(&self) -> Option<&str> {
        self.active_id.as_deref()
    }

    pub fn state(&self, id: &str) -> Option<&FocusState> {
        self.states.get(id)
    }
}

impl Default for FocusHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_focus_lifecycle() {
        let mut hook = FocusHook::new();
        hook.register("btn1");
        hook.register("btn2");

        hook.focus("btn1");
        assert!(hook.is_focused("btn1"));
        assert_eq!(hook.active_id(), Some("btn1"));

        hook.focus("btn2");
        assert!(hook.is_focused("btn2"));
        assert!(!hook.is_focused("btn1"));
        assert_eq!(hook.active_id(), Some("btn2"));

        hook.blur("btn2");
        assert!(!hook.is_focused("btn2"));
        assert_eq!(hook.active_id(), None);
    }
}
