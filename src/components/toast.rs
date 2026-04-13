//! Toast component.

/// Toast level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastLevel {
    Info,
    Success,
    Warning,
    Error,
}

/// Toast notification component.
pub struct Toast {
    pub message: String,
    pub level: ToastLevel,
}

impl Toast {
    pub fn new(message: &str) -> Self {
        Self {
            message: message.to_string(),
            level: ToastLevel::Info,
        }
    }

    pub fn level(mut self, level: ToastLevel) -> Self {
        self.level = level;
        self
    }

    pub fn render(&self) -> String {
        let (prefix, code) = match self.level {
            ToastLevel::Info => ("INFO", "36"),
            ToastLevel::Success => ("OK", "32"),
            ToastLevel::Warning => ("WARN", "33"),
            ToastLevel::Error => ("ERR", "31"),
        };
        format!("\x1b[{}m[{}] {}\x1b[0m", code, prefix, self.message)
    }
}

impl crate::reconciler::paint::Paint for Toast {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let (prefix, fg) = match self.level {
            ToastLevel::Info => (
                "INFO",
                crate::core::types::parse_color(Some("cyan".to_string())),
            ),
            ToastLevel::Success => (
                "OK",
                crate::core::types::parse_color(Some("green".to_string())),
            ),
            ToastLevel::Warning => (
                "WARN",
                crate::core::types::parse_color(Some("yellow".to_string())),
            ),
            ToastLevel::Error => (
                "ERR",
                crate::core::types::parse_color(Some("red".to_string())),
            ),
        };
        let bracket_text = format!("[{}]", prefix);
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            bracket_text.len(),
            &bracket_text,
            fg,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::BOLD,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x + bracket_text.len() + 1,
            y,
            width.saturating_sub(bracket_text.len() + 1),
            &self.message,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}
