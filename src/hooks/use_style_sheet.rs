//! useStyleSheet hook.

use std::collections::HashMap;

use crate::core::stylesheet::StyleRule;

/// Style sheet hook for managing CSS-like style rules.
pub struct StyleSheetHook {
    pub rules: HashMap<String, StyleRule>,
}

impl StyleSheetHook {
    pub fn new() -> Self {
        Self {
            rules: HashMap::new(),
        }
    }

    pub fn add_rule(&mut self, selector: &str, rule: StyleRule) {
        self.rules.insert(selector.to_string(), rule);
    }

    pub fn resolve(&self, selector: &str) -> Option<&StyleRule> {
        self.rules.get(selector)
    }

    pub fn remove_rule(&mut self, selector: &str) {
        self.rules.remove(selector);
    }
}

impl Default for StyleSheetHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_style_sheet_add_and_resolve() {
        let mut hook = StyleSheetHook::new();
        let rule = StyleRule {
            color: Some("red".into()),
            ..Default::default()
        };
        hook.add_rule(".btn", rule);
        let resolved = hook.resolve(".btn");
        assert!(resolved.is_some());
        assert_eq!(resolved.unwrap().color.as_deref(), Some("red"));
    }
}
