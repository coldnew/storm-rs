//! Accessibility detection and utilities.

use std::env;

/// Accessibility options detected from environment.
#[derive(Debug, Clone)]
pub struct AccessibilityOptions {
    pub high_contrast: bool,
    pub reduced_motion: bool,
    pub screen_reader: bool,
    pub min_contrast_ratio: f64,
}

/// Detect accessibility preferences from environment variables.
pub fn detect_accessibility() -> AccessibilityOptions {
    let high_contrast = env::var("STORM_HIGH_CONTRAST").as_deref() == Ok("1")
        || env::var("HIGH_CONTRAST").as_deref() == Ok("1");

    let reduced_motion = env::var("STORM_REDUCED_MOTION").as_deref() == Ok("1")
        || env::var("REDUCE_MOTION").as_deref() == Ok("1");

    let screen_reader = env::var("STORM_SCREEN_READER").as_deref() == Ok("1")
        || env::var("ACCESSIBILITY_ENABLED").as_deref() == Ok("1")
        || env::var("ACCESSIBILITY").as_deref() == Ok("1")
        || env::var("SCREEN_READER").as_deref() == Ok("1")
        || env::var("VOICEOVER_RUNNING").as_deref() == Ok("1")
        || env::var("NVDA_RUNNING").as_deref() == Ok("1")
        || env::var("JAWS_RUNNING").as_deref() == Ok("1");

    AccessibilityOptions {
        high_contrast,
        reduced_motion,
        screen_reader,
        min_contrast_ratio: 4.5,
    }
}

fn srgb_to_linear(channel: u8) -> f64 {
    let s = channel as f64 / 255.0;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

fn parse_hex(hex: &str) -> (u8, u8, u8) {
    let h = hex.trim_start_matches('#');
    let num = u32::from_str_radix(h, 16).unwrap_or(0);
    (
        ((num >> 16) & 0xff) as u8,
        ((num >> 8) & 0xff) as u8,
        (num & 0xff) as u8,
    )
}

/// Get the relative luminance of a hex color per WCAG 2.x.
pub fn relative_luminance(hex: &str) -> f64 {
    let (r, g, b) = parse_hex(hex);
    0.2126 * srgb_to_linear(r) + 0.7152 * srgb_to_linear(g) + 0.0722 * srgb_to_linear(b)
}

/// Calculate the contrast ratio between two hex colors.
pub fn contrast_ratio(hex1: &str, hex2: &str) -> f64 {
    let l1 = relative_luminance(hex1);
    let l2 = relative_luminance(hex2);
    let lighter = l1.max(l2);
    let darker = l1.min(l2);
    (lighter + 0.05) / (darker + 0.05)
}

/// Check if two colors meet a minimum contrast ratio.
pub fn meets_contrast(fg: &str, bg: &str, ratio: f64) -> bool {
    contrast_ratio(fg, bg) >= ratio
}

/// Announce text to screen readers via OSC 99.
pub fn announce(text: &str, priority: &str) -> String {
    let safe: String = text.chars().filter(|c| !c.is_control()).collect();
    let urgency = if priority == "assertive" { "2" } else { "0" };
    let osc = format!("\x1b]99;i=1:d=0:o=u:u={};{}\x1b\\", urgency, safe);
    if priority == "assertive" {
        osc + "\x07"
    } else {
        osc
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_contrast_ratio_black_white() {
        let ratio = contrast_ratio("#000000", "#ffffff");
        assert!(ratio > 20.0);
    }

    #[test]
    fn test_meets_contrast() {
        assert!(meets_contrast("#000000", "#ffffff", 4.5));
        assert!(!meets_contrast("#777777", "#888888", 4.5));
    }

    #[test]
    fn test_announce() {
        let out = announce("Hello", "polite");
        assert!(out.contains("Hello"));
        assert!(out.starts_with("\x1b]99;"));
    }

    #[test]
    fn test_detect_accessibility() {
        let opts = detect_accessibility();
        assert!(opts.min_contrast_ratio > 0.0);
    }
}
