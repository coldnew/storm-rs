//! useAccessibility hook.

/// Accessibility hook for screen reader and contrast utilities.
pub struct AccessibilityHook {
    pub screen_reader_enabled: bool,
    pub high_contrast: bool,
    pub reduced_motion: bool,
}

impl AccessibilityHook {
    pub fn new() -> Self {
        Self {
            screen_reader_enabled: false,
            high_contrast: false,
            reduced_motion: false,
        }
    }

    pub fn with_screen_reader(mut self, enabled: bool) -> Self {
        self.screen_reader_enabled = enabled;
        self
    }

    pub fn with_high_contrast(mut self, enabled: bool) -> Self {
        self.high_contrast = enabled;
        self
    }

    pub fn with_reduced_motion(mut self, enabled: bool) -> Self {
        self.reduced_motion = enabled;
        self
    }

    pub fn contrast_ratio(&self, fg: (u8, u8, u8), bg: (u8, u8, u8)) -> f64 {
        let l1 = relative_luminance(fg);
        let l2 = relative_luminance(bg);
        let lighter = l1.max(l2);
        let darker = l1.min(l2);
        (lighter + 0.05) / (darker + 0.05)
    }

    pub fn meets_wcag_aa(&self, fg: (u8, u8, u8), bg: (u8, u8, u8)) -> bool {
        self.contrast_ratio(fg, bg) >= 4.5
    }
}

impl Default for AccessibilityHook {
    fn default() -> Self {
        Self::new()
    }
}

fn relative_luminance(rgb: (u8, u8, u8)) -> f64 {
    let r = srgb_to_linear(rgb.0);
    let g = srgb_to_linear(rgb.1);
    let b = srgb_to_linear(rgb.2);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn srgb_to_linear(v: u8) -> f64 {
    let f = v as f64 / 255.0;
    if f <= 0.03928 {
        f / 12.92
    } else {
        ((f + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_contrast_ratio_black_white() {
        let hook = AccessibilityHook::new();
        let ratio = hook.contrast_ratio((0, 0, 0), (255, 255, 255));
        assert!(ratio > 20.0);
    }

    #[test]
    fn test_wcag_aa() {
        let hook = AccessibilityHook::new();
        assert!(hook.meets_wcag_aa((0, 0, 0), (255, 255, 255)));
        assert!(!hook.meets_wcag_aa((128, 128, 128), (140, 140, 140)));
    }
}
