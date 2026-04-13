//! Input hook - manages keyboard input handling.

use crate::input::types::{InputEvent, KeyEvent};
use std::collections::HashMap;

/// Input state.
#[derive(Debug, Clone, Default)]
pub struct InputState {
    pub last_key: Option<String>,
    pub key_count: usize,
    pub is_typing: bool,
    pub input_buffer: String,
}

/// Input hook for handling keyboard events.
pub struct InputHook {
    state: InputState,
    handlers: HashMap<String, Box<dyn Fn(&KeyEvent) -> bool + Send + Sync>>,
}

impl InputHook {
    pub fn new() -> Self {
        Self {
            state: InputState::default(),
            handlers: HashMap::new(),
        }
    }

    pub fn on_key<F>(&mut self, key: &str, handler: F)
    where
        F: Fn(&KeyEvent) -> bool + Send + Sync + 'static,
    {
        self.handlers.insert(key.to_string(), Box::new(handler));
    }

    pub fn handle_event(&mut self, event: &InputEvent) -> bool {
        match event {
            InputEvent::Key(key_event) => {
                self.state.last_key = Some(key_event.sequence.clone());
                self.state.key_count += 1;
                self.state.is_typing = key_event.char.is_some();
                if let Some(ch) = key_event.char {
                    self.state.input_buffer.push(ch);
                }

                // Check handlers
                for (spec, handler) in &self.handlers {
                    if key_event.matches(spec, false, false, false) {
                        return handler(key_event);
                    }
                }
                false
            }
            _ => false,
        }
    }

    pub fn state(&self) -> &InputState {
        &self.state
    }

    pub fn clear_buffer(&mut self) {
        self.state.input_buffer.clear();
    }

    pub fn reset(&mut self) {
        self.state = InputState::default();
    }
}

impl Default for InputHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::types::KeyName;

    #[test]
    fn test_input_hook() {
        let mut hook = InputHook::new();
        let event = InputEvent::Key(KeyEvent {
            name: KeyName::Char('a'),
            char: Some('a'),
            code: Some("a".to_string()),
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: "a".to_string(),
        });
        hook.handle_event(&event);
        assert_eq!(hook.state().key_count, 1);
        assert_eq!(hook.state().input_buffer, "a");
    }
}
