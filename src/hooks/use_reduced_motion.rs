//! useReducedMotion hook.

/// Reduced motion hook for accessibility preferences.
pub struct ReducedMotionHook {
    pub reduced_motion: bool,
}

impl ReducedMotionHook {
    pub fn new() -> Self {
        Self {
            reduced_motion: false,
        }
    }

    pub fn set_reduced_motion(&mut self, value: bool) {
        self.reduced_motion = value;
    }

    pub fn is_reduced(&self) -> bool {
        self.reduced_motion
    }
}

impl Default for ReducedMotionHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reduced_motion_toggle() {
        let mut hook = ReducedMotionHook::new();
        assert!(!hook.is_reduced());
        hook.set_reduced_motion(true);
        assert!(hook.is_reduced());
    }
}
