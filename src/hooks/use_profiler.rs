//! useProfiler hook.

/// Profiler hook for measuring frame timing performance.
pub struct ProfilerHook {
    pub is_active: bool,
    pub frame_times: Vec<f64>,
}

impl ProfilerHook {
    pub fn new() -> Self {
        Self {
            is_active: false,
            frame_times: Vec::new(),
        }
    }

    pub fn start(&mut self) {
        self.is_active = true;
    }

    pub fn stop(&mut self) {
        self.is_active = false;
    }

    pub fn record_frame(&mut self, ms: f64) {
        if self.is_active {
            self.frame_times.push(ms);
        }
    }

    pub fn avg_frame_time(&self) -> f64 {
        if self.frame_times.is_empty() {
            return 0.0;
        }
        self.frame_times.iter().sum::<f64>() / self.frame_times.len() as f64
    }

    pub fn max_frame_time(&self) -> f64 {
        self.frame_times.iter().copied().fold(0.0, f64::max)
    }

    pub fn min_frame_time(&self) -> f64 {
        self.frame_times
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min)
    }

    pub fn reset(&mut self) {
        self.frame_times.clear();
    }
}

impl Default for ProfilerHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_profiler_avg_frame_time() {
        let mut hook = ProfilerHook::new();
        hook.start();
        hook.record_frame(16.0);
        hook.record_frame(32.0);
        hook.record_frame(48.0);
        assert!((hook.avg_frame_time() - 32.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_profiler_inactive() {
        let mut hook = ProfilerHook::new();
        hook.record_frame(16.0);
        assert!(hook.frame_times.is_empty());
    }
}
