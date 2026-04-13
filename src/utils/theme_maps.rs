//! Theme color mapping utilities.

use crate::theme::StormColors;
use std::collections::HashMap;

/// Get semantic type colors from a theme.
pub fn get_type_colors(colors: &StormColors) -> HashMap<&'static str, String> {
    let mut m = HashMap::new();
    m.insert("success", colors.success.clone());
    m.insert("warning", colors.warning.clone());
    m.insert("error", colors.error.clone());
    m.insert("info", colors.info.clone());
    m
}

/// Get variant colors from a theme.
pub fn get_variant_colors(colors: &StormColors) -> HashMap<&'static str, String> {
    let mut m = HashMap::new();
    m.insert("default", colors.text.dim.clone());
    m.insert("storm", colors.brand.primary.clone());
    m.insert("success", colors.success.clone());
    m.insert("error", colors.error.clone());
    m.insert("warning", colors.warning.clone());
    m
}

/// Type-to-color map for ConfirmDialog.
pub fn get_dialog_type_colors(colors: &StormColors) -> HashMap<&'static str, String> {
    let mut m = HashMap::new();
    m.insert("info", colors.brand.primary.clone());
    m.insert("warning", colors.warning.clone());
    m.insert("danger", colors.error.clone());
    m
}

/// Variant-to-color map for ConfirmDialog action buttons.
pub fn get_dialog_variant_colors(colors: &StormColors) -> HashMap<&'static str, String> {
    let mut m = HashMap::new();
    m.insert("primary", colors.brand.primary.clone());
    m.insert("danger", colors.error.clone());
    m.insert("default", colors.text.secondary.clone());
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::default_colors;

    #[test]
    fn test_get_type_colors() {
        let colors = default_colors();
        let tc = get_type_colors(&colors);
        assert_eq!(tc.get("success").unwrap(), &colors.success);
        assert_eq!(tc.get("info").unwrap(), &colors.info);
    }

    #[test]
    fn test_get_variant_colors() {
        let colors = default_colors();
        let vc = get_variant_colors(&colors);
        assert_eq!(vc.get("storm").unwrap(), &colors.brand.primary);
    }

    #[test]
    fn test_get_dialog_type_colors() {
        let colors = default_colors();
        let dc = get_dialog_type_colors(&colors);
        assert_eq!(dc.get("danger").unwrap(), &colors.error);
    }

    #[test]
    fn test_get_dialog_variant_colors() {
        let colors = default_colors();
        let dc = get_dialog_variant_colors(&colors);
        assert_eq!(dc.get("primary").unwrap(), &colors.brand.primary);
    }
}
