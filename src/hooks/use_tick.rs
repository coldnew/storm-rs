//! useTick hook.

/// Tick hook for tracking periodic tick counts.
pub struct TickHook {
    pub count: u64,
    pub interval_ms: u64,
    pub is_running: bool,
}

impl TickHook {
    pub fn new(interval_ms: u64) -> Self {
        Self {
            count: 0,
            interval_ms,
            is_running: false,
        }
    }

    pub fn start(&mut self) {
        self.is_running = true;
    }

    pub fn stop(&mut self) {
        self.is_running = false;
    }

    pub fn tick(&mut self) {
        if self.is_running {
            self.count += 1;
        }
    }

    pub fn reset(&mut self) {
        self.count = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tick_count() {
        let mut hook = TickHook::new(100);
        hook.start();
        hook.tick();
        hook.tick();
        hook.tick();
        assert_eq!(hook.count, 3);
        hook.stop();
        hook.tick();
        assert_eq!(hook.count, 3);
    }
}
