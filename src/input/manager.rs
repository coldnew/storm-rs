//! Input manager for handling terminal input events.

use crate::input::keyboard::parse_keys;
use crate::input::mouse::{is_incomplete_mouse_sequence, parse_mouse_sequence};
use crate::input::types::{InputEvent, KeyEvent, MouseEvent, PasteEvent};

/// Type alias for key event handlers.
pub type KeyHandler = Box<dyn Fn(&KeyEvent) -> bool + Send + Sync>;

/// Type alias for mouse event handlers.
pub type MouseHandler = Box<dyn Fn(&MouseEvent) -> bool + Send + Sync>;

/// Type alias for paste event handlers.
pub type PasteHandler = Box<dyn Fn(&PasteEvent) -> bool + Send + Sync>;

/// Type alias for resize event handlers.
pub type ResizeHandler = Box<dyn Fn(usize, usize) -> bool + Send + Sync>;

/// Manages input event processing and handler registration.
pub struct InputManager {
    key_handlers: Vec<(String, KeyHandler)>,
    mouse_handlers: Vec<MouseHandler>,
    paste_handlers: Vec<PasteHandler>,
    resize_handlers: Vec<ResizeHandler>,
    default_key_handler: Option<KeyHandler>,
    is_pasting: bool,
    paste_buffer: String,
    mouse_enabled: bool,
    key_enabled: bool,
}

impl Default for InputManager {
    fn default() -> Self {
        Self::new()
    }
}

impl InputManager {
    pub fn new() -> Self {
        Self {
            key_handlers: Vec::new(),
            mouse_handlers: Vec::new(),
            paste_handlers: Vec::new(),
            resize_handlers: Vec::new(),
            default_key_handler: None,
            is_pasting: false,
            paste_buffer: String::new(),
            mouse_enabled: true,
            key_enabled: true,
        }
    }

    /// Register a key handler for a specific key combination.
    pub fn on_key<F>(&mut self, key_spec: &str, handler: F)
    where
        F: Fn(&KeyEvent) -> bool + Send + Sync + 'static,
    {
        self.key_handlers
            .push((key_spec.to_string(), Box::new(handler)));
    }

    /// Register a mouse event handler.
    pub fn on_mouse<F>(&mut self, handler: F)
    where
        F: Fn(&MouseEvent) -> bool + Send + Sync + 'static,
    {
        self.mouse_handlers.push(Box::new(handler));
    }

    /// Register a paste event handler.
    pub fn on_paste<F>(&mut self, handler: F)
    where
        F: Fn(&PasteEvent) -> bool + Send + Sync + 'static,
    {
        self.paste_handlers.push(Box::new(handler));
    }

    /// Register a resize event handler.
    pub fn on_resize<F>(&mut self, handler: F)
    where
        F: Fn(usize, usize) -> bool + Send + Sync + 'static,
    {
        self.resize_handlers.push(Box::new(handler));
    }

    /// Set the default key handler for unhandled keys.
    pub fn set_default_key_handler<F>(&mut self, handler: F)
    where
        F: Fn(&KeyEvent) -> bool + Send + Sync + 'static,
    {
        self.default_key_handler = Some(Box::new(handler));
    }

    /// Process raw input bytes and return events.
    pub fn process_input(&mut self, input: &[u8]) -> Vec<InputEvent> {
        let mut events = Vec::new();

        if self.is_pasting {
            self.process_paste_input(input, &mut events);
            return events;
        }

        // Check for bracketed paste start
        if input.windows(3).any(|w| w == b"\x1b[200~") {
            self.is_pasting = true;
            self.paste_buffer.clear();
            // Process remaining bytes after paste marker
            if let Some(pos) = input.windows(6).position(|w| w == b"\x1b[200~") {
                let remaining = &input[pos + 6..];
                if !remaining.is_empty() {
                    self.process_paste_input(remaining, &mut events);
                }
            }
            return events;
        }

        // Check for bracketed paste end
        if input.windows(3).any(|w| w == b"\x1b[201~") {
            if !self.paste_buffer.is_empty() {
                let paste_event = PasteEvent {
                    text: std::mem::take(&mut self.paste_buffer),
                };
                let text = paste_event.text.clone();
                events.push(InputEvent::Paste(paste_event));

                for handler in &self.paste_handlers {
                    if !handler(&PasteEvent { text: text.clone() }) {
                        break;
                    }
                }
            }
            self.is_pasting = false;
            return events;
        }

        // Parse keyboard input
        if self.key_enabled {
            let key_events = parse_keys(input);
            for key_event in key_events {
                let handled = self.dispatch_key(&key_event);
                if !handled {
                    events.push(InputEvent::Key(key_event));
                }
            }
        }

        // Parse mouse input
        if self.mouse_enabled && is_incomplete_mouse_sequence(input) {
            if let Some(mouse_event) = parse_mouse_sequence(input) {
                let handled = self.dispatch_mouse(&mouse_event);
                if !handled {
                    events.push(InputEvent::Mouse(mouse_event));
                }
            }
        }

        events
    }

    /// Process input during bracketed paste mode.
    fn process_paste_input(&mut self, input: &[u8], events: &mut Vec<InputEvent>) {
        // Check for paste end
        if let Some(pos) = input.windows(6).position(|w| w == b"\x1b[201~") {
            self.paste_buffer
                .push_str(&String::from_utf8_lossy(&input[..pos]));
            let text = std::mem::take(&mut self.paste_buffer);
            let paste_event = PasteEvent { text: text.clone() };
            events.push(InputEvent::Paste(paste_event));

            for handler in &self.paste_handlers {
                if !handler(&PasteEvent { text: text.clone() }) {
                    break;
                }
            }
            self.is_pasting = false;
        } else {
            self.paste_buffer.push_str(&String::from_utf8_lossy(input));
        }
    }

    /// Dispatch a key event to registered handlers.
    fn dispatch_key(&self, event: &KeyEvent) -> bool {
        // Try specific handlers
        for (spec, handler) in &self.key_handlers {
            if self.key_matches_spec(event, spec) {
                if handler(event) {
                    return true;
                }
            }
        }

        // Try default handler
        if let Some(ref handler) = self.default_key_handler {
            handler(event)
        } else {
            false
        }
    }

    /// Check if a key event matches a key specification.
    fn key_matches_spec(&self, event: &KeyEvent, spec: &str) -> bool {
        let spec = spec.to_lowercase();
        let parts: Vec<&str> = spec.split('+').collect();

        let mut expect_ctrl = false;
        let mut expect_alt = false;
        let mut expect_shift = false;
        let mut expect_key = "";

        for part in &parts {
            match *part {
                "ctrl" => expect_ctrl = true,
                "alt" => expect_alt = true,
                "shift" => expect_shift = true,
                _ => expect_key = part,
            }
        }

        if event.ctrl != expect_ctrl {
            return false;
        }
        if event.alt != expect_alt {
            return false;
        }
        if event.shift != expect_shift {
            return false;
        }

        match event.name {
            crate::input::types::KeyName::Char(c) => {
                expect_key.eq_ignore_ascii_case(&c.to_string())
            }
            crate::input::types::KeyName::Up => expect_key == "up",
            crate::input::types::KeyName::Down => expect_key == "down",
            crate::input::types::KeyName::Left => expect_key == "left",
            crate::input::types::KeyName::Right => expect_key == "right",
            crate::input::types::KeyName::Escape => expect_key == "escape",
            crate::input::types::KeyName::Enter => expect_key == "enter",
            crate::input::types::KeyName::Backspace => expect_key == "backspace",
            crate::input::types::KeyName::Delete => expect_key == "delete",
            crate::input::types::KeyName::Tab => expect_key == "tab",
            crate::input::types::KeyName::F1 => expect_key == "f1",
            crate::input::types::KeyName::F2 => expect_key == "f2",
            crate::input::types::KeyName::F3 => expect_key == "f3",
            crate::input::types::KeyName::F4 => expect_key == "f4",
            crate::input::types::KeyName::F5 => expect_key == "f5",
            crate::input::types::KeyName::F6 => expect_key == "f6",
            crate::input::types::KeyName::F7 => expect_key == "f7",
            crate::input::types::KeyName::F8 => expect_key == "f8",
            crate::input::types::KeyName::F9 => expect_key == "f9",
            crate::input::types::KeyName::F10 => expect_key == "f10",
            crate::input::types::KeyName::F11 => expect_key == "f11",
            crate::input::types::KeyName::F12 => expect_key == "f12",
            crate::input::types::KeyName::Home => expect_key == "home",
            crate::input::types::KeyName::End => expect_key == "end",
            crate::input::types::KeyName::PageUp => expect_key == "pageup",
            crate::input::types::KeyName::PageDown => expect_key == "pagedown",
            crate::input::types::KeyName::Insert => expect_key == "insert",
            crate::input::types::KeyName::Space => expect_key == "space",
            _ => false,
        }
    }

    /// Dispatch a mouse event to registered handlers.
    fn dispatch_mouse(&self, event: &MouseEvent) -> bool {
        for handler in &self.mouse_handlers {
            if handler(event) {
                return true;
            }
        }
        false
    }

    /// Handle a resize event.
    pub fn handle_resize(&self, width: usize, height: usize) {
        for handler in &self.resize_handlers {
            handler(width, height);
        }
    }

    /// Enable or disable mouse input.
    pub fn set_mouse_enabled(&mut self, enabled: bool) {
        self.mouse_enabled = enabled;
    }

    /// Enable or disable key input.
    pub fn set_key_enabled(&mut self, enabled: bool) {
        self.key_enabled = enabled;
    }

    /// Clear all registered handlers.
    pub fn clear(&mut self) {
        self.key_handlers.clear();
        self.mouse_handlers.clear();
        self.paste_handlers.clear();
        self.resize_handlers.clear();
        self.default_key_handler = None;
    }

    /// Get the number of registered key handlers.
    pub fn key_handler_count(&self) -> usize {
        self.key_handlers.len()
    }

    /// Get the number of registered mouse handlers.
    pub fn mouse_handler_count(&self) -> usize {
        self.mouse_handlers.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::types::KeyName;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn test_input_manager_creation() {
        let manager = InputManager::new();
        assert_eq!(manager.key_handler_count(), 0);
        assert_eq!(manager.mouse_handler_count(), 0);
    }

    #[test]
    fn test_register_key_handler() {
        let mut manager = InputManager::new();
        manager.on_key("q", |_| false);
        assert_eq!(manager.key_handler_count(), 1);
    }

    #[test]
    fn test_key_matching() {
        let manager = InputManager::new();

        let event = KeyEvent {
            name: KeyName::Char('q'),
            char: Some('q'),
            code: Some("q".to_string()),
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::from("q"),
        };

        assert!(manager.key_matches_spec(&event, "q"));
        assert!(!manager.key_matches_spec(&event, "ctrl+q"));
    }

    #[test]
    fn test_ctrl_key_matching() {
        let manager = InputManager::new();

        let event = KeyEvent {
            name: KeyName::Char('c'),
            char: Some('c'),
            code: Some("c".to_string()),
            ctrl: true,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::from("\x03"),
        };

        assert!(manager.key_matches_spec(&event, "ctrl+c"));
        assert!(!manager.key_matches_spec(&event, "c"));
    }
}
