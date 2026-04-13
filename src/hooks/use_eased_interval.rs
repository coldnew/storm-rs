//! useEasedInterval hook.

/// Eased interval hook for eased timing.
pub struct EasedIntervalHook {
    pub interval_ms: u64,
    pub elapsed_ms: u64,
    pub progress: f32,
    pub easing_fn: fn(f32) -> f32,
    pub is_running: bool,
}

impl EasedIntervalHook {
    pub fn new(interval_ms: u64) -> Self {
        Self {
            interval_ms,
            elapsed_ms: 0,
            progress: 0.0,
            easing_fn: |t| t,
            is_running: false,
        }
    }

    pub fn with_easing(mut self, f: fn(f32) -> f32) -> Self {
        self.easing_fn = f;
        self
    }

    pub fn start(&mut self) {
        self.is_running = true;
        self.elapsed_ms = 0;
        self.progress = 0.0;
    }

    pub fn tick(&mut self, delta_ms: u64) -> bool {
        if !self.is_running {
            return false;
        }
        self.elapsed_ms += delta_ms;
        if self.elapsed_ms >= self.interval_ms {
            self.progress = 1.0;
            self.is_running = false;
            true
        } else {
            let raw = self.elapsed_ms as f32 / self.interval_ms as f32;
            self.progress = (self.easing_fn)(raw);
            false
        }
    }

    pub fn eased_progress(&self) -> f32 {
        self.progress
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_eased_interval_completes() {
        let mut hook = EasedIntervalHook::new(100);
        hook.start();
        assert!(!hook.tick(50));
        assert!(hook.tick(60));
        assert_eq!(hook.eased_progress(), 1.0);
    }
}
