//! useCleanup hook.

/// Cleanup hook for managing cleanup callbacks.
pub struct CleanupHook {
    pub cleanup_fns: Vec<Box<dyn FnOnce()>>,
}

impl CleanupHook {
    pub fn new() -> Self {
        Self {
            cleanup_fns: Vec::new(),
        }
    }

    pub fn add(&mut self, f: Box<dyn FnOnce()>) {
        self.cleanup_fns.push(f);
    }

    pub fn run_all(&mut self) {
        let fns: Vec<_> = self.cleanup_fns.drain(..).collect();
        for f in fns {
            f();
        }
    }
}

impl Default for CleanupHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    #[test]
    fn test_cleanup_runs_all() {
        let counter = Arc::new(AtomicUsize::new(0));
        let mut hook = CleanupHook::new();
        let c = counter.clone();
        hook.add(Box::new(move || {
            c.fetch_add(1, Ordering::SeqCst);
        }));
        hook.run_all();
        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }
}
