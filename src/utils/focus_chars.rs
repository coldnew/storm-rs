//! Focus character constants for UI indicators.

use once_cell::sync::Lazy;
use std::collections::HashMap;

pub static FOCUS_CHARS: Lazy<HashMap<&'static str, &'static str>> = Lazy::new(|| {
    let mut m = HashMap::new();
    m.insert("arrow", "> ");
    m.insert("bar", "\u{258C} ");
    m.insert("highlight", "\u{25B8} ");
    m.insert("border", "> ");
    m
});

pub fn focus_char(kind: &str) -> &'static str {
    FOCUS_CHARS.get(kind).copied().unwrap_or("> ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_focus_chars() {
        assert_eq!(focus_char("arrow"), "> ");
        assert_eq!(focus_char("bar"), "\u{258C} ");
        assert_eq!(focus_char("highlight"), "\u{25B8} ");
        assert_eq!(focus_char("unknown"), "> ");
    }
}
