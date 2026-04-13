//! useAsyncCleanup hook.

/// Async cleanup hook for managing cleanup callbacks.
pub struct AsyncCleanupHook {
    pub cleanup_fns: Vec<Box<dyn FnOnce()>>,
}

impl AsyncCleanupHook {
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

impl Default for AsyncCleanupHook {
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
    fn test_async_cleanup_runs_all() {
        let counter = Arc::new(AtomicUsize::new(0));
        let mut hook = AsyncCleanupHook::new();
        let c1 = counter.clone();
        let c2 = counter.clone();
        hook.add(Box::new(move || {
            c1.fetch_add(1, Ordering::SeqCst);
        }));
        hook.add(Box::new(move || {
            c2.fetch_add(10, Ordering::SeqCst);
        }));
        hook.run_all();
        assert_eq!(counter.load(Ordering::SeqCst), 11);
    }
}
