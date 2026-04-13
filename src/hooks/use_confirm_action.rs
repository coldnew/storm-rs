//! useConfirmAction hook.

/// Confirm action hook for confirmation dialogs.
pub struct ConfirmActionHook {
    pub is_open: bool,
    pub message: String,
    pub on_confirm: Option<Box<dyn FnOnce()>>,
    pub on_cancel: Option<Box<dyn FnOnce()>>,
}

impl ConfirmActionHook {
    pub fn new() -> Self {
        Self {
            is_open: false,
            message: String::new(),
            on_confirm: None,
            on_cancel: None,
        }
    }

    pub fn request(&mut self, message: &str, on_confirm: Box<dyn FnOnce()>) {
        self.is_open = true;
        self.message = message.to_string();
        self.on_confirm = Some(on_confirm);
        self.on_cancel = None;
    }

    pub fn confirm(&mut self) {
        self.is_open = false;
        if let Some(f) = self.on_confirm.take() {
            f();
        }
    }

    pub fn cancel(&mut self) {
        self.is_open = false;
        self.on_confirm = None;
        self.on_cancel = None;
    }
}

impl Default for ConfirmActionHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    #[test]
    fn test_confirm_action_flow() {
        let confirmed = Arc::new(AtomicBool::new(false));
        let mut hook = ConfirmActionHook::new();
        let c = confirmed.clone();
        hook.request(
            "Delete?",
            Box::new(move || {
                c.store(true, Ordering::SeqCst);
            }),
        );
        assert!(hook.is_open);
        hook.confirm();
        assert!(!hook.is_open);
        assert!(confirmed.load(Ordering::SeqCst));
    }
}
