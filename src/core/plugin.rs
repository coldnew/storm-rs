//! Plugin system for extending the Storm TUI framework.

use std::collections::HashMap;

/// Plugin event types.
#[derive(Debug, Clone)]
pub enum PluginEvent {
    KeyPress {
        key: String,
        modifiers: Vec<String>,
    },
    MouseMove {
        x: usize,
        y: usize,
    },
    MouseClick {
        x: usize,
        y: usize,
        button: u8,
    },
    Resize {
        width: usize,
        height: usize,
    },
    Focus,
    Blur,
    RenderStart,
    RenderEnd {
        duration_us: u64,
    },
    Custom {
        name: String,
        data: serde_json::Value,
    },
}

/// Plugin hook registration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PluginHook {
    OnEvent,
    OnRender,
    OnResize,
    OnFocus,
    OnBlur,
    OnKey,
}

/// Plugin lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PluginState {
    Initializing,
    Active,
    Suspended,
    Disabled,
}

/// Plugin trait for extending Storm functionality.
pub trait Plugin: Send + Sync {
    /// Unique plugin identifier.
    fn id(&self) -> &str;

    /// Plugin name for display.
    fn name(&self) -> &str;

    /// Version string.
    fn version(&self) -> &str {
        "0.1.0"
    }

    /// Hooks this plugin subscribes to.
    fn hooks(&self) -> Vec<PluginHook>;

    /// Handle an event.
    fn on_event(&mut self, _event: &PluginEvent, _ctx: &mut PluginContext) -> PluginResult {
        PluginResult::PassThrough
    }

    /// Called when plugin is activated.
    fn on_activate(&mut self, _ctx: &mut PluginContext) -> PluginResult {
        PluginResult::PassThrough
    }

    /// Called when plugin is deactivated.
    fn on_deactivate(&mut self, _ctx: &mut PluginContext) -> PluginResult {
        PluginResult::PassThrough
    }

    /// Plugin-specific configuration.
    fn config(&self) -> Option<serde_json::Value> {
        None
    }

    /// Apply configuration.
    fn apply_config(&mut self, _config: &serde_json::Value) -> PluginResult {
        PluginResult::PassThrough
    }
}

/// Result of plugin event handling.
#[derive(Debug)]
pub enum PluginResult {
    /// Event should continue to other plugins.
    PassThrough,
    /// Event has been handled, stop propagation.
    Handled,
    /// Event should be consumed and modified.
    Modified(PluginEvent),
    /// Error occurred in plugin.
    Error(String),
}

/// Context passed to plugin handlers.
pub struct PluginContext {
    pub width: usize,
    pub height: usize,
    pub focused_component: Option<String>,
    pub data: HashMap<String, serde_json::Value>,
}

impl PluginContext {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            focused_component: None,
            data: HashMap::new(),
        }
    }

    pub fn set_data(&mut self, key: &str, value: serde_json::Value) {
        self.data.insert(key.to_string(), value);
    }

    pub fn get_data(&self, key: &str) -> Option<&serde_json::Value> {
        self.data.get(key)
    }
}

/// Plugin registry that manages plugin lifecycle.
pub struct PluginRegistry {
    plugins: HashMap<String, Box<dyn Plugin>>,
    context: PluginContext,
    enabled: bool,
}

impl PluginRegistry {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            plugins: HashMap::new(),
            context: PluginContext::new(width, height),
            enabled: true,
        }
    }

    pub fn register(&mut self, plugin: Box<dyn Plugin>) {
        let id = plugin.id().to_string();
        self.plugins.insert(id, plugin);
    }

    pub fn unregister(&mut self, id: &str) -> Option<Box<dyn Plugin>> {
        self.plugins.remove(id)
    }

    pub fn enable(&mut self) {
        self.enabled = true;
    }

    pub fn disable(&mut self) {
        self.enabled = false;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn dispatch_event(&mut self, event: &PluginEvent) -> PluginResult {
        if !self.enabled {
            return PluginResult::PassThrough;
        }

        for plugin in self.plugins.values_mut() {
            if plugin.hooks().contains(&PluginHook::OnEvent) {
                match plugin.on_event(event, &mut self.context) {
                    PluginResult::Handled | PluginResult::Error(_) => {
                        return plugin.on_event(event, &mut self.context);
                    }
                    PluginResult::Modified(new_event) => {
                        return plugin.on_event(&new_event, &mut self.context);
                    }
                    PluginResult::PassThrough => continue,
                }
            }
        }
        PluginResult::PassThrough
    }

    pub fn activate_all(&mut self) {
        for plugin in self.plugins.values_mut() {
            let _ = plugin.on_activate(&mut self.context);
        }
    }

    pub fn deactivate_all(&mut self) {
        for plugin in self.plugins.values_mut() {
            let _ = plugin.on_deactivate(&mut self.context);
        }
    }

    pub fn plugin_count(&self) -> usize {
        self.plugins.len()
    }

    pub fn has_plugin(&self, id: &str) -> bool {
        self.plugins.contains_key(id)
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        self.context.width = width;
        self.context.height = height;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestPlugin;

    impl Plugin for TestPlugin {
        fn id(&self) -> &str {
            "test"
        }
        fn name(&self) -> &str {
            "Test Plugin"
        }
        fn hooks(&self) -> Vec<PluginHook> {
            vec![PluginHook::OnEvent]
        }

        fn on_event(&mut self, event: &PluginEvent, _ctx: &mut PluginContext) -> PluginResult {
            match event {
                PluginEvent::KeyPress { key, .. } if key == "q" => PluginResult::Handled,
                _ => PluginResult::PassThrough,
            }
        }
    }

    #[test]
    fn test_plugin_registry() {
        let mut registry = PluginRegistry::new(80, 24);
        registry.register(Box::new(TestPlugin));
        assert_eq!(registry.plugin_count(), 1);
        assert!(registry.has_plugin("test"));
    }

    #[test]
    fn test_plugin_event_handling() {
        let mut registry = PluginRegistry::new(80, 24);
        registry.register(Box::new(TestPlugin));

        let quit_event = PluginEvent::KeyPress {
            key: "q".to_string(),
            modifiers: vec![],
        };
        let result = registry.dispatch_event(&quit_event);
        match result {
            PluginResult::Handled => {}
            _ => panic!("Expected Handled"),
        }

        let other_event = PluginEvent::KeyPress {
            key: "a".to_string(),
            modifiers: vec![],
        };
        let result = registry.dispatch_event(&other_event);
        match result {
            PluginResult::PassThrough => {}
            _ => panic!("Expected PassThrough"),
        }
    }
}
