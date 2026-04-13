//! ARIA descriptions for screen reader support.

/// Describe a button for screen readers.
pub fn describe_button(label: &str, pressed: Option<bool>) -> String {
    match pressed {
        Some(true) => format!("{}, pressed", label),
        Some(false) => format!("{}, not pressed", label),
        None => label.to_string(),
    }
}

/// Describe a checkbox for screen readers.
pub fn describe_checkbox(label: &str, checked: bool) -> String {
    if checked {
        format!("{}, checked", label)
    } else {
        format!("{}, not checked", label)
    }
}

/// Describe a text input for screen readers.
pub fn describe_text_input(label: &str, value: &str, placeholder: &str) -> String {
    let display = if value.is_empty() { placeholder } else { value };
    format!("{}, {}", label, display)
}

/// Describe a progress bar for screen readers.
pub fn describe_progress_bar(label: &str, value: f64, max: f64) -> String {
    let pct = if max > 0.0 {
        (value / max * 100.0).round() as usize
    } else {
        0
    };
    format!("{}, {}%", label, pct)
}

/// Describe a tab for screen readers.
pub fn describe_tab(label: &str, selected: bool, position: usize, total: usize) -> String {
    let sel = if selected { "selected" } else { "not selected" };
    format!("{}, {}, tab {} of {}", label, sel, position + 1, total)
}

/// Describe a menu item for screen readers.
pub fn describe_menu_item(label: &str, disabled: bool) -> String {
    if disabled {
        format!("{}, disabled", label)
    } else {
        label.to_string()
    }
}

/// Describe a tree item for screen readers.
pub fn describe_tree_item(label: &str, expanded: Option<bool>, level: usize) -> String {
    let level_str = format!("level {}", level);
    match expanded {
        Some(true) => format!("{}, expanded, {}", label, level_str),
        Some(false) => format!("{}, collapsed, {}", label, level_str),
        None => format!("{}, {}", label, level_str),
    }
}

/// Describe a list item for screen readers.
pub fn describe_list_item(label: &str, position: usize, total: usize) -> String {
    format!("{}, item {} of {}", label, position + 1, total)
}

/// Describe a dialog for screen readers.
pub fn describe_dialog(title: &str) -> String {
    format!("Dialog: {}", title)
}

/// Describe an alert for screen readers.
pub fn describe_alert(message: &str, variant: &str) -> String {
    format!("{} alert: {}", variant, message)
}

/// Convert ARIA announcement to string.
pub fn aria_to_announcement(role: &str, label: &str) -> String {
    format!("[{}] {}", role, label)
}
