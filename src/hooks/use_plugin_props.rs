//! usePluginProps hook.

use std::collections::HashMap;

/// Plugin props hook for managing plugin property key-value pairs.
pub struct PluginPropsHook {
    pub props: HashMap<String, String>,
}

impl PluginPropsHook {
    pub fn new() -> Self {
        Self {
            props: HashMap::new(),
        }
    }

    pub fn get_prop(&self, key: &str) -> Option<&str> {
        self.props.get(key).map(|s| s.as_str())
    }

    pub fn set_prop(&mut self, key: &str, value: &str) {
        self.props.insert(key.to_string(), value.to_string());
    }

    pub fn remove_prop(&mut self, key: &str) {
        self.props.remove(key);
    }

    pub fn has_prop(&self, key: &str) -> bool {
        self.props.contains_key(key)
    }
}

impl Default for PluginPropsHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plugin_props_get_set() {
        let mut hook = PluginPropsHook::new();
        assert_eq!(hook.get_prop("theme"), None);
        hook.set_prop("theme", "dark");
        assert_eq!(hook.get_prop("theme"), Some("dark"));
    }

    #[test]
    fn test_plugin_props_remove() {
        let mut hook = PluginPropsHook::new();
        hook.set_prop("debug", "true");
        assert!(hook.has_prop("debug"));
        hook.remove_prop("debug");
        assert!(!hook.has_prop("debug"));
    }
}
