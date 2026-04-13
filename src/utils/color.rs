//! Color utility functions.

/// Parse a hex color string to RGB.
pub fn hex_to_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some((r, g, b))
}

/// Convert RGB to hex string.
pub fn rgb_to_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{:02X}{:02X}{:02X}", r, g, b)
}

/// Convert RGB to nearest ANSI 256 color index.
pub fn rgb_to_ansi(r: u8, g: u8, b: u8) -> i32 {
    // Check 16 standard colors first
    let gray = (r as u32 + g as u32 + b as u32) / 3;
    if gray < 8 {
        return 16;
    }
    if gray > 248 {
        return 231;
    }

    // Check 6x6x6 color cube
    let r_idx = ((r as u32 * 5 + 127) / 255).min(5);
    let g_idx = ((g as u32 * 5 + 127) / 255).min(5);
    let b_idx = ((b as u32 * 5 + 127) / 255).min(5);
    16 + (r_idx * 36 + g_idx * 6 + b_idx) as i32
}

/// Blend two colors with a given ratio.
pub fn blend_colors(c1: (u8, u8, u8), c2: (u8, u8, u8), ratio: f32) -> (u8, u8, u8) {
    let t = ratio.clamp(0.0, 1.0);
    let r = (c1.0 as f32 * (1.0 - t) + c2.0 as f32 * t) as u8;
    let g = (c1.1 as f32 * (1.0 - t) + c2.1 as f32 * t) as u8;
    let b = (c1.2 as f32 * (1.0 - t) + c2.2 as f32 * t) as u8;
    (r, g, b)
}

/// Calculate relative luminance of an RGB color.
pub fn luminance(r: u8, g: u8, b: u8) -> f32 {
    fn linearize(c: u8) -> f32 {
        let s = c as f32 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * linearize(r) + 0.7152 * linearize(g) + 0.0722 * linearize(b)
}

/// Calculate contrast ratio between two RGB colors.
pub fn contrast_ratio(c1: (u8, u8, u8), c2: (u8, u8, u8)) -> f32 {
    let l1 = luminance(c1.0, c1.1, c1.2);
    let l2 = luminance(c2.0, c2.1, c2.2);
    let lighter = l1.max(l2);
    let darker = l1.min(l2);
    (lighter + 0.05) / (darker + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hex_to_rgb() {
        assert_eq!(hex_to_rgb("#FF0000"), Some((255, 0, 0)));
        assert_eq!(hex_to_rgb("#00FF00"), Some((0, 255, 0)));
        assert_eq!(hex_to_rgb("#0000FF"), Some((0, 0, 255)));
        assert_eq!(hex_to_rgb("#FFFFFF"), Some((255, 255, 255)));
        assert_eq!(hex_to_rgb("#000000"), Some((0, 0, 0)));
        assert_eq!(hex_to_rgb("invalid"), None);
    }

    #[test]
    fn test_rgb_to_hex() {
        assert_eq!(rgb_to_hex(255, 0, 0), "#FF0000");
        assert_eq!(rgb_to_hex(0, 255, 0), "#00FF00");
    }

    #[test]
    fn test_rgb_to_ansi() {
        let black = rgb_to_ansi(0, 0, 0);
        assert_eq!(black, 16);
        let white = rgb_to_ansi(255, 255, 255);
        assert_eq!(white, 231);
    }

    #[test]
    fn test_blend_colors() {
        let blended = blend_colors((255, 0, 0), (0, 0, 255), 0.5);
        assert_eq!(blended.0, 127);
        assert_eq!(blended.2, 127);
    }

    #[test]
    fn test_contrast_ratio() {
        let ratio = contrast_ratio((255, 255, 255), (0, 0, 0));
        assert!((ratio - 21.0).abs() < 0.1);
        let same = contrast_ratio((128, 128, 128), (128, 128, 128));
        assert!((same - 1.0).abs() < 0.001);
    }
}
