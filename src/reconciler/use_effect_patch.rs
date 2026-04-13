//! Effect cleanup tracking — simplified for Rust (no React hooks).
//!
//! Adapted from TS `use-effect-patch.ts`: in the TS version, this patches
//! React.useEffect to warn about cleanup functions. In Rust, we provide a
//! structured `EffectRegistry` that tracks effect registrations and their
//! cleanup closures, ensuring they run on unmount.

use std::collections::HashMap;

/// Maximum number of warnings emitted in "production" mode.
const MAX_PROD_WARNINGS: usize = 3;

/// An effect with its associated cleanup function.
pub struct EffectEntry {
    /// The effect's unique key.
    pub key: String,
    /// Whether the effect has an active cleanup.
    pub has_cleanup: bool,
}

/// Registry for tracking effect cleanup functions.
///
/// Since Rust doesn't have React hooks, this provides a structured way to
/// register cleanup closures that should run when the app unmounts.
/// This is the Rust equivalent of the TS `useCleanup()` pattern.
pub struct EffectRegistry {
    cleanups: HashMap<String, Box<dyn FnOnce() + Send + Sync>>,
    warned_keys: HashMap<String, bool>,
    warn_count: usize,
    max_warnings: usize,
    is_production: bool,
}

impl EffectRegistry {
    /// Create a new effect registry.
    pub fn new() -> Self {
        Self {
            cleanups: HashMap::new(),
            warned_keys: HashMap::new(),
            warn_count: 0,
            max_warnings: MAX_PROD_WARNINGS,
            is_production: false,
        }
    }

    /// Create a new effect registry with production mode.
    pub fn new_production() -> Self {
        Self {
            cleanups: HashMap::new(),
            warned_keys: HashMap::new(),
            warn_count: 0,
            max_warnings: MAX_PROD_WARNINGS,
            is_production: true,
        }
    }

    /// Register a cleanup function for an effect with the given key.
    /// If a cleanup already exists for this key, the old one is replaced.
    pub fn register_cleanup<F>(&mut self, key: &str, cleanup: F)
    where
        F: FnOnce() + Send + Sync + 'static,
    {
        self.cleanups.insert(key.to_string(), Box::new(cleanup));
    }

    /// Remove and run the cleanup for the given key.
    /// Returns true if a cleanup was found and run.
    pub fn run_cleanup(&mut self, key: &str) -> bool {
        if let Some(cleanup) = self.cleanups.remove(key) {
            cleanup();
            true
        } else {
            false
        }
    }

    /// Run all registered cleanups and clear the registry.
    pub fn run_all_cleanups(&mut self) {
        let cleanups: Vec<_> = self.cleanups.drain().collect();
        for (_, cleanup) in cleanups {
            cleanup();
        }
    }

    /// Check if an effect has a registered cleanup.
    pub fn has_cleanup(&self, key: &str) -> bool {
        self.cleanups.contains_key(key)
    }

    /// Get the number of registered cleanups.
    pub fn cleanup_count(&self) -> usize {
        self.cleanups.len()
    }

    /// Warn about useEffect-style cleanup detection.
    /// In the TS version, this patches React.useEffect. Here, we provide
    /// a method to emit a warning when manual cleanup registration is needed.
    pub fn warn_if_cleanup_needed(&mut self, key: &str) -> bool {
        if self.is_production {
            self.warn_count += 1;
            if self.warn_count <= self.max_warnings {
                return true;
            }
            if self.warn_count == self.max_warnings + 1 {
                return false;
            }
            return false;
        }

        if !self.warned_keys.contains_key(key) {
            self.warned_keys.insert(key.to_string(), true);
            return true;
        }

        false
    }

    /// Set production mode.
    pub fn set_production(&mut self, is_production: bool) {
        self.is_production = is_production;
    }

    /// Clear all registered cleanups without running them.
    pub fn clear(&mut self) {
        self.cleanups.clear();
        self.warned_keys.clear();
        self.warn_count = 0;
    }

    /// Get the warning count.
    pub fn warn_count(&self) -> usize {
        self.warn_count
    }
}

impl Default for EffectRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// A helper struct for tracking effect lifecycle within a scope.
pub struct EffectScope {
    registry: EffectRegistry,
    scope_key: String,
}

impl EffectScope {
    /// Create a new effect scope.
    pub fn new(scope_key: &str) -> Self {
        Self {
            registry: EffectRegistry::new(),
            scope_key: scope_key.to_string(),
        }
    }

    /// Register a cleanup in this scope.
    pub fn on_cleanup<F>(&mut self, key: &str, cleanup: F)
    where
        F: FnOnce() + Send + Sync + 'static,
    {
        let full_key = format!("{}:{}", self.scope_key, key);
        self.registry.register_cleanup(&full_key, cleanup);
    }

    /// Run all cleanups in this scope.
    pub fn dispose(&mut self) {
        self.registry.run_all_cleanups();
    }

    /// Check if a cleanup is registered.
    pub fn has_cleanup(&self, key: &str) -> bool {
        let full_key = format!("{}:{}", self.scope_key, key);
        self.registry.has_cleanup(&full_key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    #[test]
    fn test_register_and_run_cleanup() {
        let mut registry = EffectRegistry::new();
        let counter = Arc::new(AtomicUsize::new(0));
        let c = counter.clone();

        registry.register_cleanup("test", move || {
            c.fetch_add(1, Ordering::SeqCst);
        });

        assert!(registry.has_cleanup("test"));
        assert_eq!(registry.cleanup_count(), 1);

        let ran = registry.run_cleanup("test");
        assert!(ran);
        assert_eq!(counter.load(Ordering::SeqCst), 1);
        assert!(!registry.has_cleanup("test"));
    }

    #[test]
    fn test_run_all_cleanups() {
        let mut registry = EffectRegistry::new();
        let counter = Arc::new(AtomicUsize::new(0));
        let c1 = counter.clone();
        let c2 = counter.clone();

        registry.register_cleanup("a", move || {
            c1.fetch_add(1, Ordering::SeqCst);
        });
        registry.register_cleanup("b", move || {
            c2.fetch_add(2, Ordering::SeqCst);
        });

        registry.run_all_cleanups();
        assert_eq!(counter.load(Ordering::SeqCst), 3);
        assert_eq!(registry.cleanup_count(), 0);
    }

    #[test]
    fn test_replace_cleanup() {
        let mut registry = EffectRegistry::new();
        let counter = Arc::new(AtomicUsize::new(0));
        let c1 = counter.clone();
        let c2 = counter.clone();

        registry.register_cleanup("test", move || {
            c1.fetch_add(1, Ordering::SeqCst);
        });
        registry.register_cleanup("test", move || {
            c2.fetch_add(10, Ordering::SeqCst);
        });

        registry.run_cleanup("test");
        assert_eq!(counter.load(Ordering::SeqCst), 10);
    }

    #[test]
    fn test_production_warnings() {
        let mut registry = EffectRegistry::new_production();

        for i in 0..5 {
            let should_warn = registry.warn_if_cleanup_needed(&format!("key{}", i));
            if i < MAX_PROD_WARNINGS {
                assert!(should_warn);
            }
        }
    }

    #[test]
    fn test_dev_warnings_deduplicate() {
        let mut registry = EffectRegistry::new();

        assert!(registry.warn_if_cleanup_needed("key1"));
        assert!(!registry.warn_if_cleanup_needed("key1"));
        assert!(registry.warn_if_cleanup_needed("key2"));
    }

    #[test]
    fn test_effect_scope() {
        let mut scope = EffectScope::new("my-component");
        let counter = Arc::new(AtomicUsize::new(0));
        let c = counter.clone();

        scope.on_cleanup("timer", move || {
            c.fetch_add(1, Ordering::SeqCst);
        });

        assert!(scope.has_cleanup("timer"));

        scope.dispose();
        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn test_clear() {
        let mut registry = EffectRegistry::new();
        registry.register_cleanup("test", || {});
        assert_eq!(registry.cleanup_count(), 1);
        registry.clear();
        assert_eq!(registry.cleanup_count(), 0);
    }
}
