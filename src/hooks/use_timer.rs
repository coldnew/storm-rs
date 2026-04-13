//! useTimer hook.

/// Timer hook for measuring elapsed time.
pub struct TimerHook {
    pub elapsed_ms: u64,
    pub is_running: bool,
}

impl TimerHook {
    pub fn new() -> Self {
        Self {
            elapsed_ms: 0,
            is_running: false,
        }
    }

    pub fn start(&mut self) {
        self.is_running = true;
    }

    pub fn stop(&mut self) {
        self.is_running = false;
    }

    pub fn reset(&mut self) {
        self.elapsed_ms = 0;
        self.is_running = false;
    }

    pub fn advance(&mut self, ms: u64) {
        if self.is_running {
            self.elapsed_ms += ms;
        }
    }
}

impl Default for TimerHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timer_advance() {
        let mut hook = TimerHook::new();
        hook.start();
        hook.advance(100);
        hook.advance(50);
        assert_eq!(hook.elapsed_ms, 150);
        hook.stop();
        hook.advance(100);
        assert_eq!(hook.elapsed_ms, 150);
    }

    #[test]
    fn test_timer_reset() {
        let mut hook = TimerHook::new();
        hook.start();
        hook.advance(200);
        hook.reset();
        assert_eq!(hook.elapsed_ms, 0);
        assert!(!hook.is_running);
    }
}
