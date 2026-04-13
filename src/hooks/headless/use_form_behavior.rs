//! Form behavior — keyboard-navigable form with tab cycling and submission.

use std::collections::HashMap;

use crate::input::types::{KeyEvent, KeyName};

/// Form behavior state and handler.
pub struct FormBehavior {
    pub fields: HashMap<String, String>,
    pub focused_index: usize,
    pub field_order: Vec<String>,
}

impl FormBehavior {
    pub fn new(field_order: Vec<String>) -> Self {
        let fields = field_order
            .iter()
            .map(|k| (k.clone(), String::new()))
            .collect();
        Self {
            fields,
            focused_index: 0,
            field_order,
        }
    }

    pub fn focused_field(&self) -> Option<&str> {
        self.field_order.get(self.focused_index).map(|s| s.as_str())
    }

    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        if self.field_order.is_empty() {
            return false;
        }
        match event.name {
            KeyName::Tab => {
                if event.shift {
                    if self.focused_index > 0 {
                        self.focused_index -= 1;
                    } else {
                        self.focused_index = self.field_order.len() - 1;
                    }
                } else {
                    if self.focused_index < self.field_order.len() - 1 {
                        self.focused_index += 1;
                    } else {
                        self.focused_index = 0;
                    }
                }
                true
            }
            KeyName::Enter => true,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_form_tab_navigation() {
        let mut fb = FormBehavior::new(vec!["name".into(), "email".into(), "pass".into()]);
        assert_eq!(fb.focused_field(), Some("name"));
        fb.handle_key(&KeyEvent {
            name: KeyName::Tab,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(fb.focused_field(), Some("email"));
    }
}
