//! Key parsing utilities for keyboard shortcuts.

/// Parse a key specification string like "ctrl+shift+k" into components.
pub fn parse_key_spec(spec: &str) -> (String, bool, bool, bool, bool) {
    let parts: Vec<&str> = spec.split('+').collect();
    let mut ctrl = false;
    let mut alt = false;
    let mut shift = false;
    let mut meta = false;
    let mut key = String::new();

    for part in &parts {
        match part.to_lowercase().as_str() {
            "ctrl" | "control" => ctrl = true,
            "alt" | "option" => alt = true,
            "shift" => shift = true,
            "meta" | "cmd" | "super" => meta = true,
            _ => key = part.to_string(),
        }
    }

    (key, ctrl, alt, shift, meta)
}

/// Check if a key event matches a specification.
pub fn matches_key(
    event_key: &str,
    event_ctrl: bool,
    event_alt: bool,
    event_shift: bool,
    event_meta: bool,
    spec: &str,
) -> bool {
    let (key, ctrl, alt, shift, meta) = parse_key_spec(spec);
    event_key.eq_ignore_ascii_case(&key)
        && event_ctrl == ctrl
        && event_alt == alt
        && event_shift == shift
        && event_meta == meta
}

/// Format a key combination for display.
pub fn format_key_combo(key: &str, ctrl: bool, alt: bool, shift: bool, meta: bool) -> String {
    let mut parts = Vec::new();
    if ctrl {
        parts.push("Ctrl");
    }
    if alt {
        parts.push("Alt");
    }
    if shift {
        parts.push("Shift");
    }
    if meta {
        parts.push("Meta");
    }
    parts.push(key);
    parts.join("+")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_key() {
        let (key, ctrl, alt, shift, meta) = parse_key_spec("q");
        assert_eq!(key, "q");
        assert!(!ctrl && !alt && !shift && !meta);
    }

    #[test]
    fn test_parse_combo() {
        let (key, ctrl, alt, shift, meta) = parse_key_spec("ctrl+shift+k");
        assert_eq!(key, "k");
        assert!(ctrl && shift);
        assert!(!alt && !meta);
    }

    #[test]
    fn test_matches_key() {
        assert!(matches_key("k", true, false, true, false, "ctrl+shift+k"));
        assert!(!matches_key("k", false, false, true, false, "ctrl+shift+k"));
    }

    #[test]
    fn test_format_key_combo() {
        assert_eq!(
            format_key_combo("K", true, false, true, false),
            "Ctrl+Shift+K"
        );
    }
}
