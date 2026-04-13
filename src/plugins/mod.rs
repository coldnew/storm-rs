//! Plugin system for Storm framework.
//!
//! Built-in plugins:
//! - [`vim_mode::VimModePlugin`] — vim-style key bindings (h/j/k/l, i, Esc)
//! - [`compact_mode::CompactModePlugin`] — reduced padding/sizes for small terminals
//! - [`auto_scroll::AutoScrollPlugin`] — gg/Shift+G scroll shortcuts
//! - [`screenshot::ScreenshotPlugin`] — capture screen to SVG on Ctrl+Shift+S
//! - [`status_bar::StatusBarPlugin`] — persistent status bar at top/bottom

pub mod auto_scroll;
pub mod compact_mode;
pub mod screenshot;
pub mod status_bar;
pub mod vim_mode;

use std::collections::HashMap;

/// Plugin trait for extending Storm functionality.
pub trait StormPlugin: Send + Sync {
    fn name(&self) -> &str;
    fn version(&self) -> &str {
        "0.1.0"
    }
    fn on_activate(&mut self, _ctx: &PluginContext) {}
    fn on_deactivate(&mut self, _ctx: &PluginContext) {}
    fn on_key(&mut self, _key: &str) -> PluginResult {
        PluginResult::PassThrough
    }
    fn on_render(&mut self, _output: &mut String) -> PluginResult {
        PluginResult::PassThrough
    }
    fn on_resize(&mut self, _width: usize, _height: usize) {}
}

/// Plugin result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginResult {
    PassThrough,
    Handled,
    Modified,
    Error(String),
}

/// Plugin context.
#[derive(Debug, Clone)]
pub struct PluginContext {
    pub width: usize,
    pub height: usize,
    pub theme_name: String,
    pub config: HashMap<String, serde_json::Value>,
}

/// Plugin registry.
pub struct PluginRegistry {
    plugins: Vec<Box<dyn StormPlugin>>,
    ctx: PluginContext,
}

impl PluginRegistry {
    pub fn new(ctx: PluginContext) -> Self {
        Self {
            plugins: Vec::new(),
            ctx,
        }
    }

    pub fn register(&mut self, plugin: Box<dyn StormPlugin>) {
        let mut p = plugin;
        p.on_activate(&self.ctx);
        self.plugins.push(p);
    }

    pub fn unregister(&mut self, name: &str) {
        if let Some(idx) = self.plugins.iter().position(|p| p.name() == name) {
            self.plugins[idx].on_deactivate(&self.ctx);
            self.plugins.remove(idx);
        }
    }

    pub fn handle_key(&mut self, key: &str) -> PluginResult {
        for plugin in &mut self.plugins {
            let result = plugin.on_key(key);
            if result != PluginResult::PassThrough {
                return result;
            }
        }
        PluginResult::PassThrough
    }

    pub fn process_render(&mut self, output: &mut String) {
        for plugin in &mut self.plugins {
            let result = plugin.on_render(output);
            if result == PluginResult::Handled || matches!(result, PluginResult::Error(_)) {
                break;
            }
        }
    }

    pub fn handle_resize(&mut self, width: usize, height: usize) {
        self.ctx.width = width;
        self.ctx.height = height;
        for plugin in &mut self.plugins {
            plugin.on_resize(width, height);
        }
    }

    pub fn plugin_count(&self) -> usize {
        self.plugins.len()
    }

    pub fn has_plugin(&self, name: &str) -> bool {
        self.plugins.iter().any(|p| p.name() == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestPlugin {
        name: String,
        activated: bool,
    }

    impl StormPlugin for TestPlugin {
        fn name(&self) -> &str {
            &self.name
        }
        fn on_activate(&mut self, _ctx: &PluginContext) {
            self.activated = true;
        }
        fn on_deactivate(&mut self, _ctx: &PluginContext) {
            self.activated = false;
        }
        fn on_key(&mut self, key: &str) -> PluginResult {
            if key == "q" {
                PluginResult::Handled
            } else {
                PluginResult::PassThrough
            }
        }
    }

    #[test]
    fn test_register_plugin() {
        let ctx = PluginContext {
            width: 80,
            height: 24,
            theme_name: "default".to_string(),
            config: HashMap::new(),
        };
        let mut registry = PluginRegistry::new(ctx);
        registry.register(Box::new(TestPlugin {
            name: "test".to_string(),
            activated: false,
        }));
        assert_eq!(registry.plugin_count(), 1);
        assert!(registry.has_plugin("test"));
    }

    #[test]
    fn test_unregister_plugin() {
        let ctx = PluginContext {
            width: 80,
            height: 24,
            theme_name: "default".to_string(),
            config: HashMap::new(),
        };
        let mut registry = PluginRegistry::new(ctx);
        registry.register(Box::new(TestPlugin {
            name: "test".to_string(),
            activated: false,
        }));
        registry.unregister("test");
        assert_eq!(registry.plugin_count(), 0);
    }

    #[test]
    fn test_handle_key() {
        let ctx = PluginContext {
            width: 80,
            height: 24,
            theme_name: "default".to_string(),
            config: HashMap::new(),
        };
        let mut registry = PluginRegistry::new(ctx);
        registry.register(Box::new(TestPlugin {
            name: "test".to_string(),
            activated: false,
        }));
        assert_eq!(registry.handle_key("q"), PluginResult::Handled);
        assert_eq!(registry.handle_key("a"), PluginResult::PassThrough);
    }
}
