//! Auto-Scroll Plugin — vim-style scroll navigation shortcuts.
//!
//! Adds Shift+G (go to bottom) and gg chord (go to top) key bindings.
//! Uses an Instant-based timeout for the double-g chord detection.

use super::{PluginContext, PluginResult, StormPlugin};
use std::time::{Duration, Instant};

const CHORD_TIMEOUT: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollAction {
    None,
    ToTop,
    ToBottom,
}

pub struct AutoScrollPlugin {
    waiting_for_second_g: bool,
    g_instant: Option<Instant>,
    last_action: ScrollAction,
}

impl AutoScrollPlugin {
    pub fn new() -> Self {
        Self {
            waiting_for_second_g: false,
            g_instant: None,
            last_action: ScrollAction::None,
        }
    }

    pub fn last_action(&self) -> ScrollAction {
        self.last_action
    }

    fn reset_chord(&mut self) {
        self.waiting_for_second_g = false;
        self.g_instant = None;
    }
}

impl Default for AutoScrollPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl StormPlugin for AutoScrollPlugin {
    fn name(&self) -> &str {
        "auto-scroll"
    }

    fn on_activate(&mut self, _ctx: &PluginContext) {
        self.reset_chord();
        self.last_action = ScrollAction::None;
    }

    fn on_deactivate(&mut self, _ctx: &PluginContext) {
        self.reset_chord();
    }

    fn on_key(&mut self, key: &str) -> PluginResult {
        if key == "G" {
            self.reset_chord();
            self.last_action = ScrollAction::ToBottom;
            return PluginResult::Handled;
        }

        if key == "g" {
            if self.waiting_for_second_g {
                if let Some(instant) = self.g_instant {
                    if instant.elapsed() <= CHORD_TIMEOUT {
                        self.reset_chord();
                        self.last_action = ScrollAction::ToTop;
                        return PluginResult::Handled;
                    }
                }
            }

            self.waiting_for_second_g = true;
            self.g_instant = Some(Instant::now());
            return PluginResult::Handled;
        }

        self.reset_chord();
        PluginResult::PassThrough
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
    fn test_shift_g_scroll_to_bottom() {
        let mut plugin = AutoScrollPlugin::new();
        plugin.on_activate(&ctx());

        assert_eq!(plugin.on_key("G"), PluginResult::Handled);
        assert_eq!(plugin.last_action(), ScrollAction::ToBottom);
    }

    #[test]
    fn test_gg_chord_scroll_to_top() {
        let mut plugin = AutoScrollPlugin::new();
        plugin.on_activate(&ctx());

        assert_eq!(plugin.on_key("g"), PluginResult::Handled);
        assert_eq!(plugin.last_action(), ScrollAction::None);

        assert_eq!(plugin.on_key("g"), PluginResult::Handled);
        assert_eq!(plugin.last_action(), ScrollAction::ToTop);
    }

    #[test]
    fn test_other_key_resets_chord() {
        let mut plugin = AutoScrollPlugin::new();
        plugin.on_activate(&ctx());

        plugin.on_key("g");
        assert_eq!(plugin.on_key("j"), PluginResult::PassThrough);
    }

    #[test]
    fn test_name() {
        let plugin = AutoScrollPlugin::new();
        assert_eq!(plugin.name(), "auto-scroll");
    }

    #[test]
    fn test_deactivate_resets() {
        let mut plugin = AutoScrollPlugin::new();
        plugin.on_activate(&ctx());
        plugin.on_key("g");
        plugin.on_deactivate(&ctx());
        assert_eq!(plugin.last_action(), ScrollAction::None);
    }

    #[test]
    fn test_single_g_no_action() {
        let mut plugin = AutoScrollPlugin::new();
        plugin.on_activate(&ctx());
        plugin.on_key("g");
        assert_eq!(plugin.last_action(), ScrollAction::None);
    }
}
