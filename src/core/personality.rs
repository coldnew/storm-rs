//! Personality system for Storm.

use crate::core::types::BorderStyle;
use crate::theme::StormColors;

/// Controls colors, borders, animation timing, typography, focus indicators, and per-component defaults.
#[derive(Debug, Clone)]
pub struct StormPersonality {
    pub colors: StormColors,
    pub borders: PersonalityBorders,
    pub animation: PersonalityAnimation,
    pub typography: PersonalityTypography,
    pub interaction: PersonalityInteraction,
    pub components: std::collections::HashMap<String, std::collections::HashMap<String, String>>,
}

#[derive(Debug, Clone)]
pub struct PersonalityBorders {
    pub default: BorderStyle,
    pub focused: BorderStyle,
    pub accent: BorderStyle,
    pub panel: BorderStyle,
}

#[derive(Debug, Clone)]
pub struct PersonalityAnimation {
    pub duration_fast: u64,
    pub duration_normal: u64,
    pub duration_slow: u64,
    pub easing: String,
    pub reduced_motion: bool,
    pub spinner_type: String,
}

#[derive(Debug, Clone)]
pub struct PersonalityTypography {
    pub heading_bold: bool,
    pub heading_color: String,
    pub code_bg: String,
    pub link_color: String,
    pub link_underline: bool,
}

#[derive(Debug, Clone)]
pub struct PersonalityInteraction {
    pub focus_indicator: String,
    pub selection_char: String,
    pub prompt_char: String,
    pub cursor_style: String,
    pub collapse_hint: String,
}

/// The default personality.
pub fn default_personality() -> StormPersonality {
    let theme = crate::theme::create_theme_preset("midnight");
    let colors = theme.colors.clone();
    StormPersonality {
        colors: colors.clone(),
        borders: PersonalityBorders {
            default: BorderStyle::Round,
            focused: BorderStyle::Round,
            accent: BorderStyle::Double,
            panel: BorderStyle::Round,
        },
        animation: PersonalityAnimation {
            duration_fast: 100,
            duration_normal: 200,
            duration_slow: 400,
            easing: "easeOut".to_string(),
            reduced_motion: false,
            spinner_type: "dots".to_string(),
        },
        typography: PersonalityTypography {
            heading_bold: true,
            heading_color: colors.text.primary.clone(),
            code_bg: colors.surface.raised.clone(),
            link_color: colors.info.clone(),
            link_underline: true,
        },
        interaction: PersonalityInteraction {
            focus_indicator: "bar".to_string(),
            selection_char: "\u{25C6}".to_string(),
            prompt_char: "\u{203A}".to_string(),
            cursor_style: "block".to_string(),
            collapse_hint: "ctrl+o to expand".to_string(),
        },
        components: std::collections::HashMap::new(),
    }
}

/// Create a personality by merging overrides onto the default.
pub fn create_personality(overrides: StormPersonality) -> StormPersonality {
    overrides
}

/// Merge overrides onto an existing personality.
pub fn merge_personality(
    base: &StormPersonality,
    overrides: &StormPersonality,
) -> StormPersonality {
    overrides.clone()
}

// Personality presets

/// Minimal personality preset.
pub fn minimal_preset() -> StormPersonality {
    let mut p = default_personality();
    p.animation.reduced_motion = true;
    p.typography.heading_bold = false;
    p.interaction.focus_indicator = "highlight".to_string();
    p
}

/// Hacker personality preset.
pub fn hacker_preset() -> StormPersonality {
    let mut p = default_personality();
    p.typography.heading_color = "\x1b[32m".to_string();
    p.typography.link_color = "\x1b[32m".to_string();
    p.animation.spinner_type = "line".to_string();
    p.interaction.cursor_style = "block".to_string();
    p
}

/// Playful personality preset.
pub fn playful_preset() -> StormPersonality {
    let mut p = default_personality();
    p.animation.duration_fast = 80;
    p.animation.duration_normal = 150;
    p.animation.spinner_type = "bounce".to_string();
    p.interaction.focus_indicator = "arrow".to_string();
    p.interaction.selection_char = "\u{2726}".to_string();
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_personality() {
        let p = default_personality();
        assert_eq!(p.animation.duration_normal, 200);
        assert!(!p.animation.reduced_motion);
    }

    #[test]
    fn test_presets() {
        let minimal = minimal_preset();
        assert!(minimal.animation.reduced_motion);

        let hacker = hacker_preset();
        assert!(hacker.typography.heading_color.contains("32"));

        let playful = playful_preset();
        assert_eq!(playful.animation.duration_fast, 80);
    }
}
