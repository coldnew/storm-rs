//! Vim Mode Plugin — adds vim-style key bindings for navigation.
//!
//! Normal mode: h/j/k/l for movement, i for insert mode.
//! Insert mode: Esc returns to normal mode.

use super::{PluginContext, PluginResult, StormPlugin};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VimMode {
    Normal,
    Insert,
}

pub struct VimModePlugin {
    mode: VimMode,
}

impl VimModePlugin {
    pub fn new() -> Self {
        Self {
            mode: VimMode::Normal,
        }
    }

    pub fn is_insert_mode(&self) -> bool {
        self.mode == VimMode::Insert
    }

    pub fn is_normal_mode(&self) -> bool {
        self.mode == VimMode::Normal
    }
}

impl Default for VimModePlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl StormPlugin for VimModePlugin {
    fn name(&self) -> &str {
        "vim-mode"
    }

    fn on_activate(&mut self, _ctx: &PluginContext) {
        self.mode = VimMode::Normal;
    }

    fn on_deactivate(&mut self, _ctx: &PluginContext) {
        self.mode = VimMode::Normal;
    }

    fn on_key(&mut self, key: &str) -> PluginResult {
        match self.mode {
            VimMode::Normal => match key {
                "h" | "left" => PluginResult::Handled,
                "j" | "down" => PluginResult::Handled,
                "k" | "up" => PluginResult::Handled,
                "l" | "right" => PluginResult::Handled,
                "i" => {
                    self.mode = VimMode::Insert;
                    PluginResult::Handled
                }
                "g" => PluginResult::Handled,
                "G" => PluginResult::Handled,
                _ => PluginResult::PassThrough,
            },
            VimMode::Insert => match key {
                "Escape" => {
                    self.mode = VimMode::Normal;
                    PluginResult::Handled
                }
                _ => PluginResult::PassThrough,
            },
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
    fn test_normal_mode_navigation() {
        let mut plugin = VimModePlugin::new();
        plugin.on_activate(&ctx());
        assert!(plugin.is_normal_mode());

        assert_eq!(plugin.on_key("j"), PluginResult::Handled);
        assert_eq!(plugin.on_key("k"), PluginResult::Handled);
        assert_eq!(plugin.on_key("h"), PluginResult::Handled);
        assert_eq!(plugin.on_key("l"), PluginResult::Handled);
    }

    #[test]
    fn test_mode_switching() {
        let mut plugin = VimModePlugin::new();
        plugin.on_activate(&ctx());

        assert_eq!(plugin.on_key("i"), PluginResult::Handled);
        assert!(plugin.is_insert_mode());

        assert_eq!(plugin.on_key("Escape"), PluginResult::Handled);
        assert!(plugin.is_normal_mode());
    }

    #[test]
    fn test_insert_mode_passes_through() {
        let mut plugin = VimModePlugin::new();
        plugin.on_activate(&ctx());
        plugin.on_key("i");

        assert_eq!(plugin.on_key("a"), PluginResult::PassThrough);
        assert_eq!(plugin.on_key("j"), PluginResult::PassThrough);
    }

    #[test]
    fn test_normal_mode_passes_unknown() {
        let mut plugin = VimModePlugin::new();
        plugin.on_activate(&ctx());
        assert_eq!(plugin.on_key("x"), PluginResult::PassThrough);
    }

    #[test]
    fn test_deactivate_resets_mode() {
        let mut plugin = VimModePlugin::new();
        plugin.on_activate(&ctx());
        plugin.on_key("i");
        assert!(plugin.is_insert_mode());
        plugin.on_deactivate(&ctx());
        assert!(plugin.is_normal_mode());
    }

    #[test]
    fn test_g_keys_in_normal_mode() {
        let mut plugin = VimModePlugin::new();
        plugin.on_activate(&ctx());
        assert_eq!(plugin.on_key("g"), PluginResult::Handled);
        assert!(plugin.is_normal_mode());
        assert_eq!(plugin.on_key("G"), PluginResult::Handled);
    }
}
