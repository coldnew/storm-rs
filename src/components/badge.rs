//! Badge component - status indicator.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{rgb, Attr, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{paint_text_with_bg, ClipRect};

/// Badge variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeVariant {
    Default,
    Success,
    Warning,
    Error,
    Info,
}

impl BadgeVariant {
    pub fn color(&self) -> (u8, u8, u8) {
        match self {
            BadgeVariant::Default => (128, 128, 128),
            BadgeVariant::Success => (52, 211, 153),
            BadgeVariant::Warning => (251, 191, 36),
            BadgeVariant::Error => (248, 113, 113),
            BadgeVariant::Info => (122, 162, 247),
        }
    }
}

/// Badge component for status labels.
pub struct Badge {
    pub label: String,
    pub variant: BadgeVariant,
}

impl Badge {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            variant: BadgeVariant::Default,
        }
    }

    pub fn success(mut self) -> Self {
        self.variant = BadgeVariant::Success;
        self
    }

    pub fn warning(mut self) -> Self {
        self.variant = BadgeVariant::Warning;
        self
    }

    pub fn error(mut self) -> Self {
        self.variant = BadgeVariant::Error;
        self
    }

    pub fn info(mut self) -> Self {
        self.variant = BadgeVariant::Info;
        self
    }

    pub fn render(&self) -> String {
        let (r, g, b) = self.variant.color();
        format!("\x1b[38;2;{};{};{}m {} \x1b[0m", r, g, b, self.label)
    }
}

impl Paint for Badge {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let (r, g, b) = self.variant.color();
        let fg = rgb(r, g, b);
        let text = format!(" {} ", self.label);
        paint_text_with_bg(
            buffer,
            x,
            y,
            width.min(text.len()),
            &text,
            fg,
            DEFAULT_COLOR,
            Attr::BOLD,
            DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_badge_basic() {
        let badge = Badge::new("v1.0");
        let rendered = badge.render();
        assert!(rendered.contains("v1.0"));
    }

    #[test]
    fn test_badge_variants() {
        let success = Badge::new("OK").success();
        let rendered = success.render();
        assert!(rendered.contains("OK"));

        let error = Badge::new("FAIL").error();
        let rendered = error.render();
        assert!(rendered.contains("FAIL"));
    }
}
