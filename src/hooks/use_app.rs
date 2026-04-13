//! useApp hook.

/// App hook for top-level application lifecycle.
pub struct AppHook {
    pub is_running: bool,
    pub exit_requested: bool,
    pub exit_code: i32,
}

impl AppHook {
    pub fn new() -> Self {
        Self {
            is_running: true,
            exit_requested: false,
            exit_code: 0,
        }
    }

    pub fn exit(&mut self) {
        self.exit_requested = true;
        self.is_running = false;
    }

    pub fn exit_with_code(&mut self, code: i32) {
        self.exit_code = code;
        self.exit();
    }
}

impl Default for AppHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_exit() {
        let mut app = AppHook::new();
        app.exit();
        assert!(!app.is_running);
        assert!(app.exit_requested);
    }
}
