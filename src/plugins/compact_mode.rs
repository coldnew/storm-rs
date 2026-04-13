//! Compact Mode Plugin — reduces padding and sizes for space-constrained UIs.
//!
//! Applies compact defaults: smaller component sizes, reduced padding,
//! and tighter spacing for Modal, Card, and Button components.

use super::{PluginContext, PluginResult, StormPlugin};

pub struct CompactModePlugin {
    active: bool,
}

impl CompactModePlugin {
    pub fn new() -> Self {
        Self { active: false }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn component_defaults() -> serde_json::Value {
        serde_json::json!({
            "Modal": { "size": "sm" },
            "Card": { "padding": 0 },
            "Button": { "size": "sm" },
            "Select": { "padding": 0 },
            "Menu": { "padding": 0 },
            "ListView": { "padding": 0 },
            "Box": { "padding": 0 },
        })
    }
}

impl Default for CompactModePlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl StormPlugin for CompactModePlugin {
    fn name(&self) -> &str {
        "compact-mode"
    }

    fn on_activate(&mut self, _ctx: &PluginContext) {
        self.active = true;
    }

    fn on_deactivate(&mut self, _ctx: &PluginContext) {
        self.active = false;
    }

    fn on_key(&mut self, _key: &str) -> PluginResult {
        PluginResult::PassThrough
    }

    fn on_render(&mut self, _output: &mut String) -> PluginResult {
        if self.active {
            PluginResult::PassThrough
        } else {
            PluginResult::PassThrough
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn ctx() -> PluginContext {
        PluginContext {
            width: 80,
            height: 24,
            theme_name: "default".to_string(),
            config: HashMap::new(),
        }
    }

    #[test]
    fn test_activate() {
        let mut plugin = CompactModePlugin::new();
        assert!(!plugin.is_active());
        plugin.on_activate(&ctx());
        assert!(plugin.is_active());
    }

    #[test]
    fn test_deactivate() {
        let mut plugin = CompactModePlugin::new();
        plugin.on_activate(&ctx());
        plugin.on_deactivate(&ctx());
        assert!(!plugin.is_active());
    }

    #[test]
    fn test_name() {
        let plugin = CompactModePlugin::new();
        assert_eq!(plugin.name(), "compact-mode");
    }

    #[test]
    fn test_component_defaults() {
        let defaults = CompactModePlugin::component_defaults();
        let modal = defaults.get("Modal").unwrap();
        assert_eq!(modal["size"], "sm");
        let card = defaults.get("Card").unwrap();
        assert_eq!(card["padding"], 0);
        let button = defaults.get("Button").unwrap();
        assert_eq!(button["size"], "sm");
    }

    #[test]
    fn test_key_passthrough() {
        let mut plugin = CompactModePlugin::new();
        assert_eq!(plugin.on_key("a"), PluginResult::PassThrough);
    }

    #[test]
    fn test_render_passthrough() {
        let mut plugin = CompactModePlugin::new();
        plugin.on_activate(&ctx());
        let mut output = String::from("test");
        assert_eq!(plugin.on_render(&mut output), PluginResult::PassThrough);
    }
}
