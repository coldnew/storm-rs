//! Interval hook - periodic timer (Rust equivalent of setInterval).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// Handle for an interval timer.
pub struct IntervalHandle {
    pub id: usize,
    pub count: Arc<AtomicU64>,
    pub is_running: Arc<AtomicBool>,
}

impl IntervalHandle {
    pub fn tick_count(&self) -> u64 {
        self.count.load(Ordering::SeqCst)
    }

    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::SeqCst)
    }
}

/// Interval hook for periodic callbacks.
pub struct IntervalHook {
    intervals: Vec<IntervalHandle>,
    next_id: usize,
}

impl IntervalHook {
    pub fn new() -> Self {
        Self {
            intervals: Vec::new(),
            next_id: 0,
        }
    }

    pub fn interval<F>(&mut self, duration_ms: u64, mut callback: F) -> IntervalHandle
    where
        F: FnMut(u64) + Send + 'static,
    {
        let id = self.next_id;
        self.next_id += 1;

        let count = Arc::new(AtomicU64::new(0));
        let is_running = Arc::new(AtomicBool::new(true));
        let count_clone = count.clone();
        let running_clone = is_running.clone();

        std::thread::spawn(move || {
            let duration = Duration::from_millis(duration_ms);
            while running_clone.load(Ordering::SeqCst) {
                std::thread::sleep(duration);
                if running_clone.load(Ordering::SeqCst) {
                    let c = count_clone.fetch_add(1, Ordering::SeqCst) + 1;
                    callback(c);
                }
            }
        });

        let handle = IntervalHandle {
            id,
            count,
            is_running,
        };
        self.intervals.push(handle.clone());
        handle
    }

    pub fn clear(&mut self, handle: &IntervalHandle) {
        handle.is_running.store(false, Ordering::SeqCst);
        self.intervals.retain(|h| h.id != handle.id);
    }

    pub fn clear_all(&mut self) {
        for h in &self.intervals {
            h.is_running.store(false, Ordering::SeqCst);
        }
        self.intervals.clear();
    }
}

impl Clone for IntervalHandle {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            count: Arc::clone(&self.count),
            is_running: Arc::clone(&self.is_running),
        }
    }
}

impl Default for IntervalHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn test_interval_hook() {
        let mut hook = IntervalHook::new();
        let count = Arc::new(AtomicUsize::new(0));
        let count_clone = count.clone();

        let handle = hook.interval(50, move |_| {
            count_clone.fetch_add(1, Ordering::SeqCst);
        });

        std::thread::sleep(Duration::from_millis(120));
        hook.clear(&handle);

        assert!(count.load(Ordering::SeqCst) >= 1);
    }
}
