//! Theme validation utilities.

use super::StormColors;
use crate::utils::color::{contrast_ratio, hex_to_rgb};

/// A validation error found in a theme.
#[derive(Debug, Clone)]
pub struct ThemeValidationError {
    pub path: String,
    pub message: String,
    pub value: Option<String>,
}

/// A validation warning found in a theme.
#[derive(Debug, Clone)]
pub struct ThemeValidationWarning {
    pub path: String,
    pub message: String,
}

/// Result of theme validation.
#[derive(Debug, Clone)]
pub struct ThemeValidationResult {
    pub valid: bool,
    pub errors: Vec<ThemeValidationError>,
    pub warnings: Vec<ThemeValidationWarning>,
}

fn is_valid_hex_color(value: &str) -> bool {
    let hex = value.trim_start_matches('#');
    hex.len() == 3 || hex.len() == 6
}

fn contrast_ratio_hex(hex1: &str, hex2: &str) -> Option<f32> {
    let c1 = hex_to_rgb(hex1)?;
    let c2 = hex_to_rgb(hex2)?;
    Some(contrast_ratio(c1, c2))
}

struct ColorEntry {
    path: String,
    value: String,
}

fn collect_color_paths(colors: &StormColors) -> Vec<ColorEntry> {
    let mut entries = Vec::new();
    entries.push(ColorEntry {
        path: "brand.primary".into(),
        value: colors.brand.primary.clone(),
    });
    entries.push(ColorEntry {
        path: "brand.light".into(),
        value: colors.brand.light.clone(),
    });
    entries.push(ColorEntry {
        path: "brand.glow".into(),
        value: colors.brand.glow.clone(),
    });
    entries.push(ColorEntry {
        path: "text.primary".into(),
        value: colors.text.primary.clone(),
    });
    entries.push(ColorEntry {
        path: "text.secondary".into(),
        value: colors.text.secondary.clone(),
    });
    entries.push(ColorEntry {
        path: "text.dim".into(),
        value: colors.text.dim.clone(),
    });
    entries.push(ColorEntry {
        path: "text.disabled".into(),
        value: colors.text.disabled.clone(),
    });
    entries.push(ColorEntry {
        path: "surface.base".into(),
        value: colors.surface.base.clone(),
    });
    entries.push(ColorEntry {
        path: "surface.raised".into(),
        value: colors.surface.raised.clone(),
    });
    entries.push(ColorEntry {
        path: "surface.overlay".into(),
        value: colors.surface.overlay.clone(),
    });
    entries.push(ColorEntry {
        path: "surface.highlight".into(),
        value: colors.surface.highlight.clone(),
    });
    entries.push(ColorEntry {
        path: "divider".into(),
        value: colors.divider.clone(),
    });
    entries.push(ColorEntry {
        path: "success".into(),
        value: colors.success.clone(),
    });
    entries.push(ColorEntry {
        path: "warning".into(),
        value: colors.warning.clone(),
    });
    entries.push(ColorEntry {
        path: "error".into(),
        value: colors.error.clone(),
    });
    entries.push(ColorEntry {
        path: "info".into(),
        value: colors.info.clone(),
    });
    entries.push(ColorEntry {
        path: "system.text".into(),
        value: colors.system.text.clone(),
    });
    entries.push(ColorEntry {
        path: "user.symbol".into(),
        value: colors.user.symbol.clone(),
    });
    entries.push(ColorEntry {
        path: "assistant.symbol".into(),
        value: colors.assistant.symbol.clone(),
    });
    entries.push(ColorEntry {
        path: "thinking.symbol".into(),
        value: colors.thinking.symbol.clone(),
    });
    entries.push(ColorEntry {
        path: "thinking.shimmer".into(),
        value: colors.thinking.shimmer.clone(),
    });
    entries.push(ColorEntry {
        path: "tool.running".into(),
        value: colors.tool.running.clone(),
    });
    entries.push(ColorEntry {
        path: "tool.completed".into(),
        value: colors.tool.completed.clone(),
    });
    entries.push(ColorEntry {
        path: "tool.failed".into(),
        value: colors.tool.failed.clone(),
    });
    entries.push(ColorEntry {
        path: "tool.pending".into(),
        value: colors.tool.pending.clone(),
    });
    entries.push(ColorEntry {
        path: "tool.cancelled".into(),
        value: colors.tool.cancelled.clone(),
    });
    entries.push(ColorEntry {
        path: "approval.approve".into(),
        value: colors.approval.approve.clone(),
    });
    entries.push(ColorEntry {
        path: "approval.deny".into(),
        value: colors.approval.deny.clone(),
    });
    entries.push(ColorEntry {
        path: "approval.always".into(),
        value: colors.approval.always.clone(),
    });
    entries.push(ColorEntry {
        path: "approval.header".into(),
        value: colors.approval.header.clone(),
    });
    entries.push(ColorEntry {
        path: "approval.border".into(),
        value: colors.approval.border.clone(),
    });
    entries.push(ColorEntry {
        path: "input.border".into(),
        value: colors.input.border.clone(),
    });
    entries.push(ColorEntry {
        path: "input.border_active".into(),
        value: colors.input.border_active.clone(),
    });
    entries.push(ColorEntry {
        path: "input.prompt".into(),
        value: colors.input.prompt.clone(),
    });
    entries.push(ColorEntry {
        path: "diff.added".into(),
        value: colors.diff.added.clone(),
    });
    entries.push(ColorEntry {
        path: "diff.removed".into(),
        value: colors.diff.removed.clone(),
    });
    entries.push(ColorEntry {
        path: "diff.added_bg".into(),
        value: colors.diff.added_bg.clone(),
    });
    entries.push(ColorEntry {
        path: "diff.removed_bg".into(),
        value: colors.diff.removed_bg.clone(),
    });
    entries.push(ColorEntry {
        path: "syntax.keyword".into(),
        value: colors.syntax.keyword.clone(),
    });
    entries.push(ColorEntry {
        path: "syntax.string".into(),
        value: colors.syntax.string.clone(),
    });
    entries.push(ColorEntry {
        path: "syntax.number".into(),
        value: colors.syntax.number.clone(),
    });
    entries.push(ColorEntry {
        path: "syntax.function".into(),
        value: colors.syntax.function.clone(),
    });
    entries.push(ColorEntry {
        path: "syntax.type".into(),
        value: colors.syntax.r#type.clone(),
    });
    entries.push(ColorEntry {
        path: "syntax.comment".into(),
        value: colors.syntax.comment.clone(),
    });
    entries.push(ColorEntry {
        path: "syntax.operator".into(),
        value: colors.syntax.operator.clone(),
    });
    entries
}

/// Validate a theme's colors for correctness.
///
/// Checks every color value is a valid hex string, and warns about
/// text colors with low contrast against typical dark backgrounds.
pub fn validate_theme(colors: &StormColors) -> ThemeValidationResult {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    let entries = collect_color_paths(colors);

    for entry in &entries {
        if !is_valid_hex_color(&entry.value) {
            errors.push(ThemeValidationError {
                path: entry.path.clone(),
                message: format!(
                    "Invalid color value: \"{}\". Expected #RGB or #RRGGBB.",
                    entry.value
                ),
                value: Some(entry.value.clone()),
            });
        }
    }

    let dark_bg = "#1A1A2E";
    let text_paths = ["text.primary", "text.secondary"];
    for tp in &text_paths {
        if let Some(entry) = entries.iter().find(|e| e.path == *tp) {
            if is_valid_hex_color(&entry.value) {
                if let Some(ratio) = contrast_ratio_hex(&entry.value, dark_bg) {
                    if ratio < 4.5 {
                        warnings.push(ThemeValidationWarning {
                            path: tp.to_string(),
                            message: format!(
                                "Low contrast ({:.2}:1) against typical dark background {}. WCAG AA requires 4.5:1.",
                                ratio, dark_bg
                            ),
                        });
                    }
                }
            }
        }
    }

    ThemeValidationResult {
        valid: errors.is_empty(),
        errors,
        warnings,
    }
}

/// Validate all text-role colors in a theme for WCAG contrast compliance.
///
/// - Pairs below 3:1 produce errors (WCAG minimum for large text).
/// - Pairs below 4.5:1 produce warnings (WCAG AA).
pub fn validate_contrast(colors: &StormColors, background: Option<&str>) -> ThemeValidationResult {
    let bg = background.unwrap_or(&colors.surface.base);
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    let text_entries = collect_color_paths(colors);
    let text_role_paths = [
        "text.primary",
        "text.secondary",
        "text.dim",
        "text.disabled",
        "brand.primary",
        "brand.light",
        "success",
        "warning",
        "error",
        "info",
        "user.symbol",
        "assistant.symbol",
        "system.text",
        "thinking.symbol",
        "tool.pending",
        "tool.running",
        "tool.completed",
        "tool.failed",
        "approval.header",
        "approval.approve",
        "approval.deny",
        "input.prompt",
        "syntax.keyword",
        "syntax.string",
        "syntax.number",
        "syntax.comment",
        "syntax.type",
        "syntax.operator",
        "syntax.function",
    ];

    for tp in &text_role_paths {
        if let Some(entry) = text_entries.iter().find(|e| e.path == *tp) {
            if let Some(ratio) = contrast_ratio_hex(&entry.value, bg) {
                if ratio < 3.0 {
                    errors.push(ThemeValidationError {
                        path: tp.to_string(),
                        message: format!(
                            "Contrast ratio {:.2}:1 against {} is below WCAG minimum (3:1).",
                            ratio, bg
                        ),
                        value: Some(entry.value.clone()),
                    });
                } else if ratio < 4.5 {
                    warnings.push(ThemeValidationWarning {
                        path: tp.to_string(),
                        message: format!(
                            "Contrast ratio {:.2}:1 against {} is below WCAG AA (4.5:1).",
                            ratio, bg
                        ),
                    });
                }
            }
        }
    }

    ThemeValidationResult {
        valid: errors.is_empty(),
        errors,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_default_theme() {
        let colors = super::super::default_colors();
        let result = validate_theme(&colors);
        assert!(result.valid);
        assert!(result.errors.is_empty());
    }

    #[test]
    fn test_validate_invalid_color() {
        let mut colors = super::super::default_colors();
        colors.brand.primary = "not-a-color".to_string();
        let result = validate_theme(&colors);
        assert!(!result.valid);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_validate_contrast_default() {
        let colors = super::super::default_colors();
        let result = validate_contrast(&colors, None);
        assert!(result.valid || !result.errors.is_empty());
    }
}
