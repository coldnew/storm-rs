//! Focus manager hook - advanced focus management.

use crate::core::focus::FocusManager;

/// Focus manager hook wrapping the core FocusManager.
pub struct FocusManagerHook {
    manager: FocusManager,
}

impl FocusManagerHook {
    pub fn new() -> Self {
        Self {
            manager: FocusManager::new(),
        }
    }

    pub fn register(&mut self, id: &str, order: usize) {
        self.manager.register(id.to_string(), order);
    }

    pub fn unregister(&mut self, id: &str) {
        self.manager.unregister(id);
    }

    pub fn focus(&mut self, id: &str) {
        self.manager.focus(id);
    }

    pub fn blur(&mut self) {
        self.manager.blur();
    }

    pub fn focus_next(&mut self) {
        self.manager.focus_next();
    }

    pub fn focus_prev(&mut self) {
        self.manager.focus_prev();
    }

    pub fn focused_id(&self) -> Option<&str> {
        self.manager.focused_id()
    }

    pub fn is_focused(&self, id: &str) -> bool {
        self.manager.is_focused(id)
    }
}

impl Default for FocusManagerHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_focus_manager_hook() {
        let mut hook = FocusManagerHook::new();
        hook.register("a", 0);
        hook.register("b", 1);

        hook.focus("a");
        assert_eq!(hook.focused_id(), Some("a"));

        hook.focus_next();
        assert_eq!(hook.focused_id(), Some("b"));
    }
}
