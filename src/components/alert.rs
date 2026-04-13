//! Alert component.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, BorderStyle, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{
    paint_box_full, paint_text_with_bg, BorderDimFlags, BorderSideFlags, ClipRect,
};

/// Alert variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertVariant {
    Info,
    Success,
    Warning,
    Error,
}

/// Alert component.
pub struct Alert {
    pub title: String,
    pub message: String,
    pub variant: AlertVariant,
}

impl Alert {
    pub fn new(title: &str, message: &str) -> Self {
        Self {
            title: title.to_string(),
            message: message.to_string(),
            variant: AlertVariant::Info,
        }
    }

    pub fn variant(mut self, variant: AlertVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn render(&self) -> String {
        let (icon, code) = match self.variant {
            AlertVariant::Info => ("i", "36"),
            AlertVariant::Success => ("+", "32"),
            AlertVariant::Warning => ("!", "33"),
            AlertVariant::Error => ("x", "31"),
        };
        format!(
            "\x1b[{}m[{}] {}\x1b[0m\n{}",
            code, icon, self.title, self.message
        )
    }
}

impl Paint for Alert {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let (icon, fg) = match self.variant {
            AlertVariant::Info => ("ℹ", parse_color(Some("cyan".to_string()))),
            AlertVariant::Success => ("✔", parse_color(Some("green".to_string()))),
            AlertVariant::Warning => ("⚠", parse_color(Some("yellow".to_string()))),
            AlertVariant::Error => ("✖", parse_color(Some("red".to_string()))),
        };
        let border_style = match self.variant {
            AlertVariant::Error => BorderStyle::Double,
            _ => BorderStyle::Round,
        };
        paint_box_full(
            buffer,
            x,
            y,
            width,
            self.natural_height(width),
            Some(border_style),
            fg,
            DEFAULT_COLOR,
            None,
            clip,
            &BorderSideFlags::all(),
            &BorderDimFlags::none(),
            false,
            None,
            DEFAULT_COLOR,
        );
        paint_text_with_bg(
            buffer,
            x + 1,
            y + 1,
            1,
            icon,
            fg,
            DEFAULT_COLOR,
            Attr::BOLD,
            DEFAULT_COLOR,
            clip,
        );
        paint_text_with_bg(
            buffer,
            x + 3,
            y + 1,
            width.saturating_sub(5),
            &self.title,
            fg,
            DEFAULT_COLOR,
            Attr::BOLD,
            DEFAULT_COLOR,
            clip,
        );
        paint_text_with_bg(
            buffer,
            x + 1,
            y + 2,
            width.saturating_sub(2),
            &self.message,
            DEFAULT_COLOR,
            DEFAULT_COLOR,
            Attr::NONE,
            DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, width: usize) -> usize {
        let msg_lines = if width > 2 {
            (self.message.len() / (width - 2)).max(1)
        } else {
            1
        };
        2 + msg_lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alert_render() {
        let alert = Alert::new("Saved", "Your config is updated").variant(AlertVariant::Success);
        let rendered = alert.render();
        assert!(rendered.contains("Saved"));
        assert!(rendered.contains("updated"));
    }
}
