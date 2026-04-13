//! Colors hook - theme color access.

use crate::theme::{default_colors, StormColors};

/// Colors hook for accessing theme colors.
pub struct ColorsHook {
    colors: StormColors,
}

impl ColorsHook {
    pub fn new() -> Self {
        Self {
            colors: default_colors(),
        }
    }

    pub fn with_colors(colors: StormColors) -> Self {
        Self { colors }
    }

    pub fn colors(&self) -> &StormColors {
        &self.colors
    }

    pub fn primary(&self) -> &str {
        &self.colors.brand.primary
    }

    pub fn text_primary(&self) -> &str {
        &self.colors.text.primary
    }

    pub fn success(&self) -> &str {
        &self.colors.success
    }

    pub fn error(&self) -> &str {
        &self.colors.error
    }

    pub fn warning(&self) -> &str {
        &self.colors.warning
    }

    pub fn surface_base(&self) -> &str {
        &self.colors.surface.base
    }

    pub fn update_colors(&mut self, colors: StormColors) {
        self.colors = colors;
    }
}

impl Default for ColorsHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_colors_hook() {
        let hook = ColorsHook::new();
        assert_eq!(hook.primary(), "#82AAFF");
        assert_eq!(hook.text_primary(), "#D4D4D4");
        assert_eq!(hook.success(), "#34D399");
        assert_eq!(hook.error(), "#F87171");
    }
}
