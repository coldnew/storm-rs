//! usePlugin hook.

/// Plugin hook for plugin registration management.
pub struct PluginHook {
    pub plugin_name: String,
    pub is_registered: bool,
}

impl PluginHook {
    pub fn new(plugin_name: &str) -> Self {
        Self {
            plugin_name: plugin_name.to_string(),
            is_registered: false,
        }
    }

    pub fn register(&mut self) {
        self.is_registered = true;
    }

    pub fn unregister(&mut self) {
        self.is_registered = false;
    }

    pub fn toggle(&mut self) {
        self.is_registered = !self.is_registered;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plugin_register_unregister() {
        let mut hook = PluginHook::new("my-plugin");
        assert!(!hook.is_registered);
        hook.register();
        assert!(hook.is_registered);
        hook.unregister();
        assert!(!hook.is_registered);
    }

    #[test]
    fn test_plugin_toggle() {
        let mut hook = PluginHook::new("test");
        hook.toggle();
        assert!(hook.is_registered);
        hook.toggle();
        assert!(!hook.is_registered);
    }
}
