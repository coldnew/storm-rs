//! Accordion behavior — keyboard-navigable accordion sections.

use crate::input::types::{KeyEvent, KeyName};

/// A section definition for the accordion.
#[derive(Debug, Clone)]
pub struct AccordionSection {
    pub key: String,
    pub title: String,
}

/// Props for a section returned by `get_section_props`.
#[derive(Debug, Clone)]
pub struct AccordionSectionProps {
    pub is_open: bool,
    pub is_focused: bool,
    pub index: usize,
}

/// Accordion behavior state and handler.
pub struct AccordionBehavior {
    sections: Vec<AccordionSection>,
    open_keys: Vec<String>,
    focused_index: usize,
    exclusive: bool,
}

impl AccordionBehavior {
    pub fn new(sections: Vec<AccordionSection>, open_keys: Vec<String>, exclusive: bool) -> Self {
        let focused_index = if sections.is_empty() { 0 } else { 0 };
        Self {
            sections,
            open_keys,
            focused_index,
            exclusive,
        }
    }

    pub fn sections(&self) -> &[AccordionSection] {
        &self.sections
    }

    pub fn set_sections(&mut self, sections: Vec<AccordionSection>) {
        self.sections = sections;
        if self.focused_index >= self.sections.len() && !self.sections.is_empty() {
            self.focused_index = self.sections.len() - 1;
        }
    }

    pub fn open_keys(&self) -> &[String] {
        &self.open_keys
    }

    pub fn set_open_keys(&mut self, keys: Vec<String>) {
        self.open_keys = keys;
    }

    pub fn focused_index(&self) -> usize {
        self.focused_index
    }

    pub fn is_open(&self, key: &str) -> bool {
        self.open_keys.iter().any(|k| k == key)
    }

    pub fn toggle(&mut self, key: &str) {
        if self.is_open(key) {
            self.open_keys.retain(|k| k != key);
        } else {
            if self.exclusive {
                self.open_keys.clear();
            }
            self.open_keys.push(key.to_string());
        }
    }

    pub fn get_section_props(&self, key: &str) -> AccordionSectionProps {
        let index = self.sections.iter().position(|s| s.key == key);
        AccordionSectionProps {
            is_open: self.is_open(key),
            is_focused: index == Some(self.focused_index),
            index: index.unwrap_or(0),
        }
    }

    /// Handle a keyboard event. Returns true if the event was consumed.
    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        if self.sections.is_empty() {
            return false;
        }
        match event.name {
            KeyName::Up => {
                if self.focused_index > 0 {
                    self.focused_index -= 1;
                } else {
                    self.focused_index = self.sections.len() - 1;
                }
                true
            }
            KeyName::Down => {
                if self.focused_index < self.sections.len() - 1 {
                    self.focused_index += 1;
                } else {
                    self.focused_index = 0;
                }
                true
            }
            KeyName::Enter | KeyName::Space => {
                let key = self.sections.get(self.focused_index).map(|s| s.key.clone());
                if let Some(key) = key {
                    self.toggle(&key);
                }
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_accordion_toggle() {
        let mut acc = AccordionBehavior::new(
            vec![
                AccordionSection {
                    key: "a".into(),
                    title: "A".into(),
                },
                AccordionSection {
                    key: "b".into(),
                    title: "B".into(),
                },
            ],
            vec![],
            false,
        );
        assert!(!acc.is_open("a"));
        acc.toggle("a");
        assert!(acc.is_open("a"));
        acc.toggle("a");
        assert!(!acc.is_open("a"));
    }

    #[test]
    fn test_accordion_exclusive() {
        let mut acc = AccordionBehavior::new(
            vec![
                AccordionSection {
                    key: "a".into(),
                    title: "A".into(),
                },
                AccordionSection {
                    key: "b".into(),
                    title: "B".into(),
                },
            ],
            vec![],
            true,
        );
        acc.toggle("a");
        assert!(acc.is_open("a"));
        acc.toggle("b");
        assert!(!acc.is_open("a"));
        assert!(acc.is_open("b"));
    }

    #[test]
    fn test_accordion_navigation() {
        let mut acc = AccordionBehavior::new(
            vec![
                AccordionSection {
                    key: "a".into(),
                    title: "A".into(),
                },
                AccordionSection {
                    key: "b".into(),
                    title: "B".into(),
                },
            ],
            vec![],
            false,
        );
        assert_eq!(acc.focused_index(), 0);
        acc.handle_key(&KeyEvent {
            name: KeyName::Down,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(acc.focused_index(), 1);
        acc.handle_key(&KeyEvent {
            name: KeyName::Down,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(acc.focused_index(), 0);
    }
}
