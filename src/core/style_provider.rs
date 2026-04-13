//! StyleProvider — injects a StyleSheet into the component tree.

use crate::core::stylesheet::{StyleRule, StyleSheet};
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

thread_local! {
    static CURRENT_STYLESHEET: RefCell<Option<StyleSheet>> = RefCell::new(None);
}

pub struct StyleProvider;

impl StyleProvider {
    pub fn with_sheet<F, R>(sheet: &StyleSheet, f: F) -> R
    where
        F: FnOnce() -> R,
    {
        CURRENT_STYLESHEET.with(|cs| {
            let mut borrowed = cs.borrow_mut();
            let prev = borrowed.take();
            *borrowed = Some(sheet.clone_rules());
            drop(borrowed);
            let result = f();
            CURRENT_STYLESHEET.with(|cs2| {
                let mut borrowed2 = cs2.borrow_mut();
                *borrowed2 = prev;
            });
            result
        })
    }
}

pub fn use_styles(
    type_name: &str,
    class_name: Option<&str>,
    id: Option<&str>,
    states: Option<&HashSet<String>>,
) -> StyleRule {
    CURRENT_STYLESHEET.with(|cs| {
        let borrowed = cs.borrow();
        match borrowed.as_ref() {
            Some(sheet) => sheet.resolve(type_name, class_name, states, None, id),
            None => StyleRule::default(),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::stylesheet::create_style_sheet;
    use std::collections::HashMap;

    #[test]
    fn test_use_styles_no_provider() {
        let result = use_styles("Text", None, None, None);
        assert!(result.color.is_none());
    }

    #[test]
    fn test_use_styles_with_provider() {
        let mut rules = HashMap::new();
        rules.insert(
            "Text".to_string(),
            StyleRule {
                color: Some("white".to_string()),
                ..Default::default()
            },
        );
        let sheet = create_style_sheet(rules);
        let result = StyleProvider::with_sheet(&sheet, || use_styles("Text", None, None, None));
        assert_eq!(result.color.as_deref(), Some("white"));
    }

    #[test]
    fn test_use_styles_with_class() {
        let mut rules = HashMap::new();
        rules.insert(
            "Text.title".to_string(),
            StyleRule {
                bold: Some(true),
                ..Default::default()
            },
        );
        let sheet = create_style_sheet(rules);
        let result =
            StyleProvider::with_sheet(&sheet, || use_styles("Text", Some("title"), None, None));
        assert_eq!(result.bold, Some(true));
    }
}
