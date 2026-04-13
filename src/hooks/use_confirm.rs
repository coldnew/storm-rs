//! Confirm hook - confirmation dialog state.

/// Confirm state.
#[derive(Debug, Clone, Default)]
pub struct ConfirmState {
    pub is_open: bool,
    pub message: String,
    pub title: String,
    pub confirmed: Option<bool>,
}

/// Confirm hook for confirmation dialogs.
pub struct ConfirmHook {
    state: ConfirmState,
}

impl ConfirmHook {
    pub fn new() -> Self {
        Self {
            state: ConfirmState::default(),
        }
    }

    pub fn open(&mut self, message: &str, title: &str) {
        self.state = ConfirmState {
            is_open: true,
            message: message.to_string(),
            title: title.to_string(),
            confirmed: None,
        };
    }

    pub fn confirm(&mut self) {
        self.state.confirmed = Some(true);
        self.state.is_open = false;
    }

    pub fn cancel(&mut self) {
        self.state.confirmed = Some(false);
        self.state.is_open = false;
    }

    pub fn close(&mut self) {
        self.state.is_open = false;
    }

    pub fn state(&self) -> &ConfirmState {
        &self.state
    }

    pub fn is_open(&self) -> bool {
        self.state.is_open
    }
}

impl Default for ConfirmHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_confirm_hook() {
        let mut hook = ConfirmHook::new();
        assert!(!hook.is_open());

        hook.open("Delete item?", "Confirm");
        assert!(hook.is_open());
        assert_eq!(hook.state().message, "Delete item?");

        hook.confirm();
        assert!(!hook.is_open());
        assert_eq!(hook.state().confirmed, Some(true));
    }
}
