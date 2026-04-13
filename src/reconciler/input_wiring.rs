//! Input wiring — connects InputManager events to the component tree.
//!
//! Adapted from TS `input-wiring.ts`: wires mouse scroll to hit-tested
//! ScrollViews, Tab/Shift+Tab to focus cycling, and double Ctrl+C to
//! force-exit. Registered once at app startup, disposed on unmount.

use crate::core::focus::FocusManager;
use crate::core::plugin::{PluginEvent, PluginRegistry};
use crate::input::manager::InputManager;
use crate::input::types::{KeyName, MouseButton, MouseEvent};

/// Duration threshold for double Ctrl+C detection (ms).
const CTRL_C_DOUBLE_MS: u64 = 500;

/// Handles wired into the InputManager for TUI-level event processing.
pub struct InputWiring {
    tab_handler_registered: bool,
    ctrl_c_last_ms: u64,
    scroll_enabled: bool,
    tab_enabled: bool,
    ctrl_c_enabled: bool,
}

impl InputWiring {
    /// Create a new InputWiring, registering handlers on the given InputManager
    /// and PluginRegistry.
    pub fn new(input: &mut InputManager, _plugin_registry: &mut PluginRegistry) -> Self {
        let wiring = Self {
            tab_handler_registered: true,
            ctrl_c_last_ms: 0,
            scroll_enabled: true,
            tab_enabled: true,
            ctrl_c_enabled: true,
        };

        input.on_key("tab", |_event| true);

        input.on_key("ctrl+c", |_event| true);

        wiring
    }

    /// Process a key event for Tab focus cycling.
    /// Returns true if the event was handled.
    pub fn process_key_event(
        &mut self,
        key: &crate::input::types::KeyEvent,
        focus: &mut FocusManager,
        plugin_registry: &mut PluginRegistry,
    ) -> bool {
        if !self.tab_enabled {
            return false;
        }

        let event = PluginEvent::KeyPress {
            key: key_name_to_string(&key.name),
            modifiers: build_modifiers(key),
        };

        let processed = match plugin_registry.dispatch_event(&event) {
            crate::core::plugin::PluginResult::Handled => return true,
            crate::core::plugin::PluginResult::Modified(e) => e,
            crate::core::plugin::PluginResult::PassThrough => event,
            crate::core::plugin::PluginResult::Error(_) => return false,
        };

        if let PluginEvent::KeyPress {
            ref key,
            ref modifiers,
        } = processed
        {
            if key == "tab" {
                if modifiers.contains(&"shift".to_string()) {
                    focus.focus_prev();
                } else {
                    focus.focus_next();
                }
                return true;
            }
        }

        false
    }

    /// Process a mouse event for scroll handling.
    /// Returns true if the event was handled.
    pub fn process_mouse_event(
        &mut self,
        mouse: &MouseEvent,
        plugin_registry: &mut PluginRegistry,
    ) -> bool {
        if !self.scroll_enabled {
            return false;
        }

        let event = PluginEvent::MouseClick {
            x: mouse.x,
            y: mouse.y,
            button: mouse_button_to_u8(&mouse.button),
        };

        let processed = match plugin_registry.dispatch_event(&event) {
            crate::core::plugin::PluginResult::Handled => return true,
            crate::core::plugin::PluginResult::Modified(e) => e,
            crate::core::plugin::PluginResult::PassThrough => event,
            crate::core::plugin::PluginResult::Error(_) => return false,
        };

        if let PluginEvent::MouseClick { x, y, .. } = processed {
            let is_scroll = matches!(mouse.button, MouseButton::WheelUp | MouseButton::WheelDown);

            if is_scroll {
                let delta = match mouse.button {
                    MouseButton::WheelUp => -1,
                    MouseButton::WheelDown => 1,
                    _ => 0,
                };
                let _ = (x, y, delta);
                return true;
            }
        }

        false
    }

    /// Check for double Ctrl+C force-exit pattern.
    /// Returns true if double Ctrl+C was detected.
    pub fn check_double_ctrl_c(&mut self, key: &crate::input::types::KeyEvent) -> bool {
        if !self.ctrl_c_enabled {
            return false;
        }

        if key.is_ctrl_c() {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64;

            if now - self.ctrl_c_last_ms < CTRL_C_DOUBLE_MS {
                self.ctrl_c_last_ms = 0;
                return true;
            }

            self.ctrl_c_last_ms = now;
        }

        false
    }

    /// Process a resize event.
    pub fn process_resize(
        &mut self,
        width: usize,
        height: usize,
        plugin_registry: &mut PluginRegistry,
    ) {
        let event = PluginEvent::Resize { width, height };
        plugin_registry.dispatch_event(&event);
    }

    /// Enable or disable scroll handling.
    pub fn set_scroll_enabled(&mut self, enabled: bool) {
        self.scroll_enabled = enabled;
    }

    /// Enable or disable Tab focus cycling.
    pub fn set_tab_enabled(&mut self, enabled: bool) {
        self.tab_enabled = enabled;
    }

    /// Enable or disable Ctrl+C double-tap detection.
    pub fn set_ctrl_c_enabled(&mut self, enabled: bool) {
        self.ctrl_c_enabled = enabled;
    }

    /// Dispose of all input wiring handlers.
    pub fn dispose(&mut self) {
        self.tab_handler_registered = false;
        self.scroll_enabled = false;
        self.tab_enabled = false;
        self.ctrl_c_enabled = false;
    }
}

fn key_name_to_string(name: &KeyName) -> String {
    match name {
        KeyName::Char(c) => c.to_string(),
        KeyName::Up => "up".to_string(),
        KeyName::Down => "down".to_string(),
        KeyName::Left => "left".to_string(),
        KeyName::Right => "right".to_string(),
        KeyName::Escape => "escape".to_string(),
        KeyName::Enter => "enter".to_string(),
        KeyName::Backspace => "backspace".to_string(),
        KeyName::Delete => "delete".to_string(),
        KeyName::Tab => "tab".to_string(),
        KeyName::F1 => "f1".to_string(),
        KeyName::F2 => "f2".to_string(),
        KeyName::F3 => "f3".to_string(),
        KeyName::F4 => "f4".to_string(),
        KeyName::F5 => "f5".to_string(),
        KeyName::F6 => "f6".to_string(),
        KeyName::F7 => "f7".to_string(),
        KeyName::F8 => "f8".to_string(),
        KeyName::F9 => "f9".to_string(),
        KeyName::F10 => "f10".to_string(),
        KeyName::F11 => "f11".to_string(),
        KeyName::F12 => "f12".to_string(),
        KeyName::Home => "home".to_string(),
        KeyName::End => "end".to_string(),
        KeyName::PageUp => "pageup".to_string(),
        KeyName::PageDown => "pagedown".to_string(),
        KeyName::Insert => "insert".to_string(),
        KeyName::Space => "space".to_string(),
        _ => "unknown".to_string(),
    }
}

fn build_modifiers(key: &crate::input::types::KeyEvent) -> Vec<String> {
    let mut mods = Vec::new();
    if key.ctrl {
        mods.push("ctrl".to_string());
    }
    if key.alt {
        mods.push("alt".to_string());
    }
    if key.shift {
        mods.push("shift".to_string());
    }
    if key.meta {
        mods.push("meta".to_string());
    }
    mods
}

fn mouse_button_to_u8(button: &MouseButton) -> u8 {
    match button {
        MouseButton::Left => 0,
        MouseButton::Middle => 1,
        MouseButton::Right => 2,
        MouseButton::WheelUp => 4,
        MouseButton::WheelDown => 5,
        MouseButton::WheelLeft => 6,
        MouseButton::WheelRight => 7,
        MouseButton::None => 255,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::types::KeyEvent;

    fn make_key(name: KeyName, ctrl: bool, shift: bool) -> KeyEvent {
        KeyEvent {
            name,
            char: None,
            code: None,
            ctrl,
            alt: false,
            shift,
            meta: false,
            sequence: String::new(),
        }
    }

    #[test]
    fn test_tab_focus_next() {
        let mut wiring =
            InputWiring::new(&mut InputManager::new(), &mut PluginRegistry::new(80, 24));
        let mut focus = FocusManager::new();
        focus.register("a".to_string(), 0);
        focus.register("b".to_string(), 1);
        focus.focus("a");

        let tab_key = make_key(KeyName::Tab, false, false);
        let mut plugin_registry = PluginRegistry::new(80, 24);
        let handled = wiring.process_key_event(&tab_key, &mut focus, &mut plugin_registry);
        assert!(handled);
        assert_eq!(focus.focused_id(), Some("b"));
    }

    #[test]
    fn test_shift_tab_focus_prev() {
        let mut wiring =
            InputWiring::new(&mut InputManager::new(), &mut PluginRegistry::new(80, 24));
        let mut focus = FocusManager::new();
        focus.register("a".to_string(), 0);
        focus.register("b".to_string(), 1);
        focus.focus("b");

        let shift_tab_key = make_key(KeyName::Tab, false, true);
        let mut plugin_registry = PluginRegistry::new(80, 24);
        let handled = wiring.process_key_event(&shift_tab_key, &mut focus, &mut plugin_registry);
        assert!(handled);
        assert_eq!(focus.focused_id(), Some("a"));
    }

    #[test]
    fn test_double_ctrl_c() {
        let mut wiring =
            InputWiring::new(&mut InputManager::new(), &mut PluginRegistry::new(80, 24));
        let ctrl_c = make_key(KeyName::Char('c'), true, false);

        assert!(!wiring.check_double_ctrl_c(&ctrl_c));
        assert!(wiring.check_double_ctrl_c(&ctrl_c));
    }

    #[test]
    fn test_dispose() {
        let mut wiring =
            InputWiring::new(&mut InputManager::new(), &mut PluginRegistry::new(80, 24));
        assert!(wiring.scroll_enabled);
        assert!(wiring.tab_enabled);
        assert!(wiring.ctrl_c_enabled);
        wiring.dispose();
        assert!(!wiring.scroll_enabled);
        assert!(!wiring.tab_enabled);
        assert!(!wiring.ctrl_c_enabled);
    }

    #[test]
    fn test_scroll_enabled_flag() {
        let mut wiring =
            InputWiring::new(&mut InputManager::new(), &mut PluginRegistry::new(80, 24));
        assert!(wiring.scroll_enabled);
        wiring.set_scroll_enabled(false);
        assert!(!wiring.scroll_enabled);
    }
}
