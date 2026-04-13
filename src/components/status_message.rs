//! StatusMessage component.

/// Status message variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusVariant {
    Info,
    Success,
    Warning,
    Error,
}

/// Status message component.
pub struct StatusMessage {
    pub message: String,
    pub variant: StatusVariant,
}

impl StatusMessage {
    pub fn new(message: &str) -> Self {
        Self {
            message: message.to_string(),
            variant: StatusVariant::Info,
        }
    }

    pub fn variant(mut self, variant: StatusVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn render(&self) -> String {
        let (prefix, code) = match self.variant {
            StatusVariant::Info => ("INFO", "36"),
            StatusVariant::Success => ("OK", "32"),
            StatusVariant::Warning => ("WARN", "33"),
            StatusVariant::Error => ("ERR", "31"),
        };
        format!("\x1b[{}m[{}] {}\x1b[0m", code, prefix, self.message)
    }
}

impl crate::reconciler::paint::Paint for StatusMessage {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let (prefix, fg) = match self.variant {
            StatusVariant::Info => (
                "INFO",
                crate::core::types::parse_color(Some("cyan".to_string())),
            ),
            StatusVariant::Success => (
                "OK",
                crate::core::types::parse_color(Some("green".to_string())),
            ),
            StatusVariant::Warning => (
                "WARN",
                crate::core::types::parse_color(Some("yellow".to_string())),
            ),
            StatusVariant::Error => (
                "ERR",
                crate::core::types::parse_color(Some("red".to_string())),
            ),
        };
        let bracket = format!("[{}]", prefix);
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            bracket.len(),
            &bracket,
            fg,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::BOLD,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x + bracket.len() + 1,
            y,
            width.saturating_sub(bracket.len() + 1),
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
