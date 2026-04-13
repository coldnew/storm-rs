//! Toast behavior — keyboard-dismissible toast notifications.

use crate::input::types::{KeyEvent, KeyName};

/// A single toast entry.
#[derive(Debug, Clone)]
pub struct ToastEntry {
    pub id: String,
    pub message: String,
}

/// Toast behavior state and handler.
pub struct ToastBehavior {
    pub toasts: Vec<ToastEntry>,
}

impl ToastBehavior {
    pub fn new(toasts: Vec<ToastEntry>) -> Self {
        Self { toasts }
    }

    pub fn dismiss(&mut self, id: &str) {
        self.toasts.retain(|t| t.id != id);
    }

    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        match event.name {
            KeyName::Escape => {
                if let Some(last) = self.toasts.last() {
                    let id = last.id.clone();
                    self.dismiss(&id);
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_toast_escape_dismisses() {
        let mut tb = ToastBehavior::new(vec![ToastEntry {
            id: "t1".into(),
            message: "Hello".into(),
        }]);
        assert_eq!(tb.toasts.len(), 1);
        tb.handle_key(&KeyEvent {
            name: KeyName::Escape,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert!(tb.toasts.is_empty());
    }
}
