//! Hotkey hook - keyboard shortcut management.

use crate::hooks::key_utils::parse_key_spec;
use std::collections::HashMap;

/// Hotkey binding.
#[derive(Debug, Clone)]
pub struct HotkeyBinding {
    pub spec: String,
    pub description: String,
    pub enabled: bool,
}

/// Hotkey hook for managing keyboard shortcuts.
pub struct HotkeyHook {
    bindings: HashMap<String, Box<dyn Fn() + Send + Sync>>,
    descriptions: HashMap<String, HotkeyBinding>,
}

impl HotkeyHook {
    pub fn new() -> Self {
        Self {
            bindings: HashMap::new(),
            descriptions: HashMap::new(),
        }
    }

    pub fn register<F>(&mut self, spec: &str, callback: F)
    where
        F: Fn() + Send + Sync + 'static,
    {
        self.bindings.insert(spec.to_string(), Box::new(callback));
    }

    pub fn register_with_desc<F>(&mut self, spec: &str, description: &str, callback: F)
    where
        F: Fn() + Send + Sync + 'static,
    {
        self.bindings.insert(spec.to_string(), Box::new(callback));
        self.descriptions.insert(
            spec.to_string(),
            HotkeyBinding {
                spec: spec.to_string(),
                description: description.to_string(),
                enabled: true,
            },
        );
    }

    pub fn handle_key(&self, key: &str, ctrl: bool, alt: bool, shift: bool, meta: bool) -> bool {
        for (spec, callback) in &self.bindings {
            let (spec_key, spec_ctrl, spec_alt, spec_shift, spec_meta) = parse_key_spec(spec);
            if key.eq_ignore_ascii_case(&spec_key)
                && ctrl == spec_ctrl
                && alt == spec_alt
                && shift == spec_shift
                && meta == spec_meta
            {
                callback();
                return true;
            }
        }
        false
    }

    pub fn bindings(&self) -> Vec<&HotkeyBinding> {
        self.descriptions.values().collect()
    }

    pub fn unregister(&mut self, spec: &str) {
        self.bindings.remove(spec);
        self.descriptions.remove(spec);
    }

    pub fn clear(&mut self) {
        self.bindings.clear();
        self.descriptions.clear();
    }

    pub fn binding_count(&self) -> usize {
        self.bindings.len()
    }
}

impl Default for HotkeyHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn test_hotkey_register() {
        let mut hook = HotkeyHook::new();
        hook.register("q", || {});
        assert_eq!(hook.binding_count(), 1);
    }

    #[test]
    fn test_hotkey_trigger() {
        let mut hook = HotkeyHook::new();
        let triggered = std::sync::Arc::new(AtomicBool::new(false));
        let triggered_clone = triggered.clone();

        hook.register("ctrl+q", move || {
            triggered_clone.store(true, Ordering::SeqCst);
        });

        assert!(hook.handle_key("q", true, false, false, false));
        assert!(triggered.load(Ordering::SeqCst));
    }

    #[test]
    fn test_hotkey_no_trigger() {
        let mut hook = HotkeyHook::new();
        hook.register("ctrl+q", || {});
        assert!(!hook.handle_key("q", false, false, false, false));
    }
}
