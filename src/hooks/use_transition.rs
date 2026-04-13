//! useTransition hook.

/// Transition hook for enter/exit transition state.
pub struct TransitionHook {
    pub is_entering: bool,
    pub progress: f64,
}

impl TransitionHook {
    pub fn new() -> Self {
        Self {
            is_entering: false,
            progress: 0.0,
        }
    }

    pub fn start_enter(&mut self) {
        self.is_entering = true;
        self.progress = 0.0;
    }

    pub fn start_exit(&mut self) {
        self.is_entering = false;
        self.progress = 1.0;
    }

    pub fn update(&mut self, delta: f64) {
        if self.is_entering {
            self.progress = (self.progress + delta).min(1.0);
        } else {
            self.progress = (self.progress - delta).max(0.0);
        }
    }

    pub fn is_complete(&self) -> bool {
        if self.is_entering {
            self.progress >= 1.0
        } else {
            self.progress <= 0.0
        }
    }
}

impl Default for TransitionHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transition_enter() {
        let mut hook = TransitionHook::new();
        hook.start_enter();
        assert!(hook.is_entering);
        assert_eq!(hook.progress, 0.0);
        hook.update(0.5);
        assert_eq!(hook.progress, 0.5);
        hook.update(0.6);
        assert!(hook.is_complete());
    }

    #[test]
    fn test_transition_exit() {
        let mut hook = TransitionHook::new();
        hook.start_exit();
        assert!(!hook.is_entering);
        hook.update(0.5);
        assert_eq!(hook.progress, 0.5);
        hook.update(0.6);
        assert!(hook.is_complete());
    }
}
