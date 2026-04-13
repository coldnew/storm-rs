//! Timeout hook - delayed callback (Rust equivalent of setTimeout).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// Handle for a timeout timer.
pub struct TimeoutHandle {
    pub id: usize,
    pub is_pending: Arc<AtomicBool>,
    pub is_cancelled: Arc<AtomicBool>,
}

impl TimeoutHandle {
    pub fn is_pending(&self) -> bool {
        self.is_pending.load(Ordering::SeqCst)
    }

    pub fn is_cancelled(&self) -> bool {
        self.is_cancelled.load(Ordering::SeqCst)
    }
}

/// Timeout hook for delayed callbacks.
pub struct TimeoutHook {
    timeouts: Vec<TimeoutHandle>,
    next_id: usize,
}

impl TimeoutHook {
    pub fn new() -> Self {
        Self {
            timeouts: Vec::new(),
            next_id: 0,
        }
    }

    pub fn timeout<F>(&mut self, duration_ms: u64, callback: F) -> TimeoutHandle
    where
        F: FnOnce() + Send + 'static,
    {
        let id = self.next_id;
        self.next_id += 1;

        let is_pending = Arc::new(AtomicBool::new(true));
        let is_cancelled = Arc::new(AtomicBool::new(false));
        let pending_clone = is_pending.clone();
        let cancelled_clone = is_cancelled.clone();

        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(duration_ms));
            if !cancelled_clone.load(Ordering::SeqCst) {
                pending_clone.store(false, Ordering::SeqCst);
                callback();
            }
        });

        let handle = TimeoutHandle {
            id,
            is_pending,
            is_cancelled,
        };
        self.timeouts.push(handle.clone());
        handle
    }

    pub fn cancel(&mut self, handle: &TimeoutHandle) {
        handle.is_cancelled.store(true, Ordering::SeqCst);
        handle.is_pending.store(false, Ordering::SeqCst);
        self.timeouts.retain(|h| h.id != handle.id);
    }

    pub fn cancel_all(&mut self) {
        for h in &self.timeouts {
            h.is_cancelled.store(true, Ordering::SeqCst);
            h.is_pending.store(false, Ordering::SeqCst);
        }
        self.timeouts.clear();
    }
}

impl Clone for TimeoutHandle {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            is_pending: Arc::clone(&self.is_pending),
            is_cancelled: Arc::clone(&self.is_cancelled),
        }
    }
}

impl Default for TimeoutHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn test_timeout_hook() {
        let mut hook = TimeoutHook::new();
        let count = Arc::new(AtomicUsize::new(0));
        let count_clone = count.clone();

        let handle = hook.timeout(50, move || {
            count_clone.fetch_add(1, Ordering::SeqCst);
        });

        assert!(handle.is_pending());
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(count.load(Ordering::SeqCst), 1);
        assert!(!handle.is_pending());
    }

    #[test]
    fn test_timeout_cancel() {
        let mut hook = TimeoutHook::new();
        let count = Arc::new(AtomicUsize::new(0));
        let count_clone = count.clone();

        let handle = hook.timeout(200, move || {
            count_clone.fetch_add(1, Ordering::SeqCst);
        });

        hook.cancel(&handle);
        std::thread::sleep(Duration::from_millis(250));
        assert_eq!(count.load(Ordering::SeqCst), 0);
    }
}
