//! Theme loading, parsing, and saving utilities.

use super::utils::deep_merge;
use super::StormColors;
use serde_json::Value;
use std::fs;
use std::path::Path;

const THEME_SIZE_LIMIT: usize = 1024 * 1024;

/// Load a theme from a JSON file, deep-merging with defaults.
pub fn load_theme(path: &Path) -> Result<StormColors, String> {
    let json = fs::read_to_string(path).map_err(|e| e.to_string())?;
    parse_theme(&json)
}

/// Parse a theme from a JSON string, deep-merging with defaults.
pub fn parse_theme(json: &str) -> Result<StormColors, String> {
    if json.len() > THEME_SIZE_LIMIT {
        return Err("Theme file exceeds 1MB limit".to_string());
    }
    let parsed: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    if !parsed.is_object() {
        return Err("Theme JSON must be a plain object".to_string());
    }
    let default_json = serde_json::to_value(super::default_colors()).map_err(|e| e.to_string())?;
    let merged = deep_merge(&default_json, &parsed);
    serde_json::from_value(merged).map_err(|e| e.to_string())
}

/// Save a theme to a JSON file with pretty-printed output.
pub fn save_theme(theme: &StormColors, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let json = serde_json::to_string_pretty(theme).map_err(|e| e.to_string())? + "\n";
    fs::write(path, json).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_parse_theme_full() {
        let colors = super::super::default_colors();
        let json = serde_json::to_string_pretty(&colors).unwrap();
        let parsed = parse_theme(&json).unwrap();
        assert_eq!(parsed.brand.primary, colors.brand.primary);
    }

    #[test]
    fn test_parse_theme_partial() {
        let json = r#"{"brand": {"primary": "\u0023FF0000"}}"#;
        let parsed = parse_theme(json).unwrap();
        assert_eq!(parsed.brand.primary, "#FF0000");
        assert_eq!(parsed.success, super::super::default_colors().success);
    }

    #[test]
    fn test_parse_theme_not_object() {
        let json = r#"[1,2,3]"#;
        let result = parse_theme(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_save_and_load_theme() {
        let dir = std::env::temp_dir().join("storm_test_theme");
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("test_theme.json");
        let colors = super::super::default_colors();
        save_theme(&colors, &path).unwrap();
        let loaded = load_theme(&path).unwrap();
        assert_eq!(loaded.brand.primary, colors.brand.primary);
        let _ = fs::remove_dir_all(&dir);
    }
}
