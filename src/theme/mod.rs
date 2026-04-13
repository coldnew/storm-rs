//! Theme system with color presets, provider, validation, and shade generation.

pub mod colors;
pub mod loader;
pub mod presets;
pub mod provider;
pub mod shades;
pub mod spacing;
pub mod utils;
pub mod validate;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub use loader::{load_theme, parse_theme, save_theme};
pub use presets::*;
pub use provider::{default_theme_with_shades, ThemeContext, ThemeProvider, ThemeWithShades};
pub use shades::{generate_shades, generate_theme_shades, ColorShades, ThemeShades};
pub use spacing::{spacing_to_chars, SpacingToken};
pub use utils::{deep_merge, is_plain_object};
pub use validate::{
    validate_contrast, validate_theme, ThemeValidationError, ThemeValidationResult,
    ThemeValidationWarning,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StormColors {
    pub brand: BrandColors,
    pub text: TextColors,
    pub surface: SurfaceColors,
    pub divider: String,
    pub success: String,
    pub warning: String,
    pub error: String,
    pub info: String,
    pub system: SystemColors,
    pub user: UserColors,
    pub assistant: AssistantColors,
    pub thinking: ThinkingColors,
    pub tool: ToolColors,
    pub approval: ApprovalColors,
    pub input: InputColors,
    pub diff: DiffColors,
    pub syntax: SyntaxColors,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrandColors {
    pub primary: String,
    pub light: String,
    pub glow: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextColors {
    pub primary: String,
    pub secondary: String,
    pub dim: String,
    pub disabled: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurfaceColors {
    pub base: String,
    pub raised: String,
    pub overlay: String,
    pub highlight: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemColors {
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserColors {
    pub symbol: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantColors {
    pub symbol: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThinkingColors {
    pub symbol: String,
    pub shimmer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolColors {
    pub running: String,
    pub completed: String,
    pub failed: String,
    pub pending: String,
    pub cancelled: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalColors {
    pub approve: String,
    pub deny: String,
    pub always: String,
    pub header: String,
    pub border: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputColors {
    pub border: String,
    pub border_active: String,
    pub prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffColors {
    pub added: String,
    pub removed: String,
    pub added_bg: String,
    pub removed_bg: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyntaxColors {
    pub keyword: String,
    pub string: String,
    pub number: String,
    pub function: String,
    pub r#type: String,
    pub comment: String,
    pub operator: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub colors: StormColors,
    pub spacing: Spacing,
    pub borders: HashMap<String, String>,
    pub extensions: HashMap<String, serde_json::Value>,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            colors: default_colors(),
            spacing: Spacing::default(),
            borders: HashMap::new(),
            extensions: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spacing {
    pub xs: usize,
    pub sm: usize,
    pub md: usize,
    pub lg: usize,
    pub xl: usize,
    pub xxl: usize,
}

impl Default for Spacing {
    fn default() -> Self {
        Self {
            xs: 0,
            sm: 1,
            md: 2,
            lg: 3,
            xl: 4,
            xxl: 6,
        }
    }
}

pub fn default_colors() -> StormColors {
    colors::default_colors()
}

pub fn create_theme_preset(name: &str) -> Theme {
    let colors = match name {
        "arctic" => presets::arctic_colors(),
        "midnight" => presets::midnight_colors(),
        "ember" => presets::ember_colors(),
        "mist" => presets::mist_colors(),
        "voltage" => presets::voltage_colors(),
        "dusk" => presets::dusk_colors(),
        "horizon" => presets::horizon_colors(),
        "neon" => presets::neon_colors(),
        "calm" => presets::calm_colors(),
        "highContrast" => presets::high_contrast_colors(),
        "monochrome" => presets::monochrome_colors(),
        _ => return Theme::default(),
    };
    Theme {
        name: name.to_string(),
        colors,
        spacing: Spacing::default(),
        borders: HashMap::new(),
        extensions: HashMap::new(),
    }
}

pub fn extend_theme(base: &Theme, extensions: HashMap<String, serde_json::Value>) -> Theme {
    let mut theme = base.clone();
    theme.extensions.extend(extensions);
    theme
}

pub fn create_theme(json: serde_json::Value) -> Result<Theme, String> {
    serde_json::from_value(json).map_err(|e| e.to_string())
}

pub fn serialize_theme(theme: &Theme) -> Result<String, String> {
    serde_json::to_string_pretty(theme).map_err(|e| e.to_string())
}

pub fn parse_theme_json(json: &str) -> Result<Theme, String> {
    serde_json::from_str(json).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_theme() {
        let theme = Theme::default();
        assert_eq!(theme.name, "default");
        assert_eq!(theme.colors.brand.primary, "#82AAFF");
    }

    #[test]
    fn test_create_preset() {
        let theme = create_theme_preset("arctic");
        assert_eq!(theme.name, "arctic");
        assert_eq!(theme.colors.brand.primary, "#89CFF0");
    }

    #[test]
    fn test_all_presets() {
        let presets = [
            "arctic",
            "midnight",
            "ember",
            "mist",
            "voltage",
            "dusk",
            "horizon",
            "neon",
            "calm",
            "highContrast",
            "monochrome",
        ];
        for name in &presets {
            let theme = create_theme_preset(name);
            assert_eq!(theme.name, *name);
        }
    }

    #[test]
    fn test_unknown_preset_defaults() {
        let theme = create_theme_preset("unknown");
        assert_eq!(theme.name, "default");
    }

    #[test]
    fn test_extend_theme() {
        let base = Theme::default();
        let mut extensions = HashMap::new();
        extensions.insert("custom_key".to_string(), serde_json::json!("custom_value"));
        let extended = extend_theme(&base, extensions);
        assert_eq!(
            extended
                .extensions
                .get("custom_key")
                .unwrap()
                .as_str()
                .unwrap(),
            "custom_value"
        );
    }

    #[test]
    fn test_serialize_parse_roundtrip() {
        let theme = Theme::default();
        let json = serialize_theme(&theme).unwrap();
        let parsed = parse_theme_json(&json).unwrap();
        assert_eq!(parsed.name, theme.name);
        assert_eq!(parsed.colors.brand.primary, theme.colors.brand.primary);
    }
}
