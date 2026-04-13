//! Color shade generation for themes.

use crate::utils::color::{hex_to_rgb, rgb_to_hex};

/// Shades generated from a single base color.
#[derive(Debug, Clone)]
pub struct ColorShades {
    pub base: String,
    pub lighten1: String,
    pub lighten2: String,
    pub lighten3: String,
    pub darken1: String,
    pub darken2: String,
    pub darken3: String,
}

fn lighten(hex: &str, amount: f32) -> String {
    let (r, g, b) = match hex_to_rgb(hex) {
        Some(rgb) => rgb,
        None => return hex.to_string(),
    };
    let nr = (r as f32 + (255.0 - r as f32) * amount).round() as u8;
    let ng = (g as f32 + (255.0 - g as f32) * amount).round() as u8;
    let nb = (b as f32 + (255.0 - b as f32) * amount).round() as u8;
    rgb_to_hex(nr, ng, nb)
}

fn darken(hex: &str, amount: f32) -> String {
    let (r, g, b) = match hex_to_rgb(hex) {
        Some(rgb) => rgb,
        None => return hex.to_string(),
    };
    let nr = (r as f32 * (1.0 - amount)).round() as u8;
    let ng = (g as f32 * (1.0 - amount)).round() as u8;
    let nb = (b as f32 * (1.0 - amount)).round() as u8;
    rgb_to_hex(nr, ng, nb)
}

/// Generate 6 shades from a base hex color.
pub fn generate_shades(hex: &str) -> ColorShades {
    ColorShades {
        base: hex.to_string(),
        lighten1: lighten(hex, 0.15),
        lighten2: lighten(hex, 0.30),
        lighten3: lighten(hex, 0.45),
        darken1: darken(hex, 0.15),
        darken2: darken(hex, 0.30),
        darken3: darken(hex, 0.45),
    }
}

/// Shades for all semantic colors in a theme.
#[derive(Debug, Clone)]
pub struct ThemeShades {
    pub brand: ColorShades,
    pub success: ColorShades,
    pub warning: ColorShades,
    pub error: ColorShades,
    pub info: ColorShades,
}

/// Generate shades for all semantic colors from a theme's color palette.
pub fn generate_theme_shades(
    brand_primary: &str,
    success: &str,
    warning: &str,
    error: &str,
    info: &str,
) -> ThemeShades {
    ThemeShades {
        brand: generate_shades(brand_primary),
        success: generate_shades(success),
        warning: generate_shades(warning),
        error: generate_shades(error),
        info: generate_shades(info),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_shades() {
        let shades = generate_shades("#82AAFF");
        assert_eq!(shades.base, "#82AAFF");
        assert_ne!(shades.lighten1, shades.base);
        assert_ne!(shades.darken1, shades.base);
    }

    #[test]
    fn test_lighten_makes_brighter() {
        let shades = generate_shades("#000000");
        assert_eq!(shades.lighten1, "#262626");
    }

    #[test]
    fn test_darken_makes_darker() {
        let shades = generate_shades("#FFFFFF");
        assert_eq!(shades.darken1, "#D9D9D9");
    }

    #[test]
    fn test_generate_theme_shades() {
        let ts = generate_theme_shades("#82AAFF", "#34D399", "#FBBF24", "#F87171", "#7AA2F7");
        assert_eq!(ts.brand.base, "#82AAFF");
        assert_eq!(ts.success.base, "#34D399");
    }
}
