//! Personality presets.

use super::personality::{
    default_personality, hacker_preset, minimal_preset, playful_preset, StormPersonality,
};

/// Get a named personality preset.
pub fn get_preset(name: &str) -> Option<StormPersonality> {
    match name {
        "default" => Some(default_personality()),
        "minimal" => Some(minimal_preset()),
        "hacker" => Some(hacker_preset()),
        "playful" => Some(playful_preset()),
        _ => None,
    }
}

/// List all available preset names.
pub fn list_presets() -> Vec<&'static str> {
    vec!["default", "minimal", "hacker", "playful"]
}
