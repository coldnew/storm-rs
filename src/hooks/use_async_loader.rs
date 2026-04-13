//! Async loader hook - loading state management.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Async state.
#[derive(Debug, Clone)]
pub struct AsyncState<T> {
    pub data: Option<T>,
    pub is_loading: bool,
    pub error: Option<String>,
}

/// Async loader hook for managing async operations.
pub struct AsyncLoaderHook<T: Clone + Send + 'static> {
    state: AsyncState<T>,
    is_loading: Arc<AtomicBool>,
}

impl<T: Clone + Send + 'static> AsyncLoaderHook<T> {
    pub fn new() -> Self {
        Self {
            state: AsyncState {
                data: None,
                is_loading: false,
                error: None,
            },
            is_loading: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn load<F>(&mut self, loader: F)
    where
        F: FnOnce() -> Result<T, String> + Send + 'static,
    {
        self.state.is_loading = true;
        self.state.error = None;
        self.is_loading.store(true, Ordering::SeqCst);

        let loading_flag = self.is_loading.clone();
        // We use a channel to communicate back
        let (tx, rx) = std::sync::mpsc::channel::<Result<T, String>>();

        std::thread::spawn(move || {
            let result = loader();
            loading_flag.store(false, Ordering::SeqCst);
            let _ = tx.send(result);
        });

        // For sync testing, we don't block here. The caller should poll.
        // In a real app, this would integrate with an event loop.
        drop(rx);
    }

    pub fn state(&self) -> &AsyncState<T> {
        &self.state
    }

    pub fn is_loading(&self) -> bool {
        self.is_loading.load(Ordering::SeqCst)
    }

    pub fn set_data(&mut self, data: T) {
        self.state.data = Some(data);
        self.state.is_loading = false;
        self.is_loading.store(false, Ordering::SeqCst);
    }

    pub fn set_error(&mut self, error: String) {
        self.state.error = Some(error);
        self.state.is_loading = false;
        self.is_loading.store(false, Ordering::SeqCst);
    }
}

impl<T: Clone + Send + 'static> Default for AsyncLoaderHook<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_async_loader() {
        let mut hook: AsyncLoaderHook<String> = AsyncLoaderHook::new();
        assert!(!hook.is_loading());
        assert!(hook.state().data.is_none());

        hook.set_data("loaded".to_string());
        assert_eq!(hook.state().data, Some("loaded".to_string()));
        assert!(!hook.is_loading());
    }

    #[test]
    fn test_async_loader_error() {
        let mut hook: AsyncLoaderHook<String> = AsyncLoaderHook::new();
        hook.set_error("not found".to_string());
        assert_eq!(hook.state().error, Some("not found".to_string()));
    }
}
