//! useAdaptive hook.

/// Adaptive hook for terminal capability detection.
pub struct AdaptiveHook {
    pub color_depth: usize,
    pub supports_unicode: bool,
    pub supports_mouse: bool,
    pub supports_kitty_keyboard: bool,
    pub width: usize,
    pub height: usize,
}

impl AdaptiveHook {
    pub fn new() -> Self {
        Self {
            color_depth: 256,
            supports_unicode: true,
            supports_mouse: true,
            supports_kitty_keyboard: false,
            width: 80,
            height: 24,
        }
    }

    pub fn with_color_depth(mut self, depth: usize) -> Self {
        self.color_depth = depth;
        self
    }

    pub fn with_size(mut self, width: usize, height: usize) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn best_border_char(&self) -> char {
        if self.supports_unicode {
            '─'
        } else {
            '-'
        }
    }

    pub fn best_box_style(&self) -> (&'static str, &'static str, &'static str, &'static str) {
        if self.supports_unicode {
            ("┌", "┐", "└", "┘")
        } else {
            ("+", "+", "+", "+")
        }
    }
}

impl Default for AdaptiveHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adaptive_border_unicode() {
        let hook = AdaptiveHook::new();
        assert_eq!(hook.best_border_char(), '─');
    }

    #[test]
    fn test_adaptive_border_ascii() {
        let hook = AdaptiveHook {
            supports_unicode: false,
            ..AdaptiveHook::new()
        };
        let (tl, _, _, _) = hook.best_box_style();
        assert_eq!(tl, "+");
    }
}
