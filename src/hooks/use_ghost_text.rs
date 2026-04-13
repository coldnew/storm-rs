//! useGhostText hook.

/// Ghost text hook for inline suggestions.
pub struct GhostTextHook {
    pub suggestion: Option<String>,
    pub visible: bool,
    pub accepted: bool,
}

impl GhostTextHook {
    pub fn new() -> Self {
        Self {
            suggestion: None,
            visible: false,
            accepted: false,
        }
    }

    pub fn suggest(&mut self, text: &str) {
        self.suggestion = Some(text.to_string());
        self.visible = true;
        self.accepted = false;
    }

    pub fn accept(&mut self) -> Option<String> {
        if self.visible {
            self.accepted = true;
            self.visible = false;
            self.suggestion.take()
        } else {
            None
        }
    }

    pub fn dismiss(&mut self) {
        self.suggestion = None;
        self.visible = false;
    }
}

impl Default for GhostTextHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ghost_text_accept() {
        let mut hook = GhostTextHook::new();
        hook.suggest("world");
        let accepted = hook.accept();
        assert_eq!(accepted, Some("world".to_string()));
    }

    #[test]
    fn test_ghost_text_dismiss() {
        let mut hook = GhostTextHook::new();
        hook.suggest("world");
        hook.dismiss();
        assert!(!hook.visible);
    }
}
