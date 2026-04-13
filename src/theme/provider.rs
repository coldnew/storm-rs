//! Theme provider and context for managing active theme state.

use super::shades::generate_theme_shades;
use super::shades::ThemeShades;
use super::StormColors;
use std::cell::RefCell;
use std::rc::Rc;

/// A theme paired with its precomputed shade palette.
#[derive(Debug, Clone)]
pub struct ThemeWithShades {
    pub colors: StormColors,
    pub shades: ThemeShades,
}

impl ThemeWithShades {
    pub fn new(colors: StormColors) -> Self {
        let shades = generate_theme_shades(
            &colors.brand.primary,
            &colors.success,
            &colors.warning,
            &colors.error,
            &colors.info,
        );
        Self { colors, shades }
    }
}

/// Theme context providing the current active theme with shades.
#[derive(Debug, Clone)]
pub struct ThemeContext {
    inner: Rc<RefCell<ThemeWithShades>>,
}

impl ThemeContext {
    pub fn new(theme: ThemeWithShades) -> Self {
        Self {
            inner: Rc::new(RefCell::new(theme)),
        }
    }

    pub fn get(&self) -> std::cell::Ref<'_, ThemeWithShades> {
        self.inner.borrow()
    }

    pub fn set(&self, theme: ThemeWithShades) {
        *self.inner.borrow_mut() = theme;
    }

    pub fn set_colors(&self, colors: StormColors) {
        *self.inner.borrow_mut() = ThemeWithShades::new(colors);
    }
}

impl Default for ThemeContext {
    fn default() -> Self {
        Self::new(ThemeWithShades::new(super::default_colors()))
    }
}

/// Theme provider that holds the current theme context and keeps it in sync.
pub struct ThemeProvider {
    context: ThemeContext,
}

impl ThemeProvider {
    pub fn new(colors: StormColors) -> Self {
        Self {
            context: ThemeContext::new(ThemeWithShades::new(colors)),
        }
    }

    pub fn context(&self) -> &ThemeContext {
        &self.context
    }

    pub fn set_theme(&mut self, colors: StormColors) {
        self.context.set_colors(colors);
    }
}

impl Default for ThemeProvider {
    fn default() -> Self {
        Self::new(super::default_colors())
    }
}

/// Convenience function to get a default ThemeWithShades.
pub fn default_theme_with_shades() -> ThemeWithShades {
    ThemeWithShades::new(super::default_colors())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_with_shades() {
        let tws = default_theme_with_shades();
        assert_eq!(tws.colors.brand.primary, "#82AAFF");
        assert_eq!(tws.shades.brand.base, "#82AAFF");
    }

    #[test]
    fn test_theme_context() {
        let ctx = ThemeContext::default();
        assert_eq!(ctx.get().colors.brand.primary, "#82AAFF");
    }

    #[test]
    fn test_theme_context_update() {
        let ctx = ThemeContext::default();
        let mut colors = super::super::default_colors();
        colors.brand.primary = "#FF0000".to_string();
        ctx.set_colors(colors);
        assert_eq!(ctx.get().colors.brand.primary, "#FF0000");
    }

    #[test]
    fn test_theme_provider() {
        let mut provider = ThemeProvider::default();
        assert_eq!(provider.context().get().colors.brand.primary, "#82AAFF");
        let mut colors = super::super::default_colors();
        colors.brand.primary = "#00FF00".to_string();
        provider.set_theme(colors);
        assert_eq!(provider.context().get().colors.brand.primary, "#00FF00");
    }
}
