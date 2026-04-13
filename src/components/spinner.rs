//! Spinner component - loading indicator.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{Attr, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{paint_text_with_bg, ClipRect};

/// Spinner animation type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpinnerType {
    Dots,
    Line,
    Bounce,
    Arrow,
    Custom(Vec<&'static str>),
}

impl SpinnerType {
    pub fn frames(&self) -> Vec<&'static str> {
        match self {
            SpinnerType::Dots => vec!["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"],
            SpinnerType::Line => vec!["-", "\\", "|", "/"],
            SpinnerType::Bounce => vec!["●○○○", "○●○○", "○○●○", "○○○●"],
            SpinnerType::Arrow => vec!["←", "↖", "↑", "↗", "→", "↘", "↓", "↙"],
            SpinnerType::Custom(frames) => frames.clone(),
        }
    }
}

/// Spinner component for loading indicators.
pub struct Spinner {
    pub spinner_type: SpinnerType,
    pub label: Option<String>,
    pub frame_index: usize,
    pub color: Option<String>,
}

impl Spinner {
    pub fn new() -> Self {
        Self {
            spinner_type: SpinnerType::Dots,
            label: None,
            frame_index: 0,
            color: None,
        }
    }

    pub fn with_type(mut self, t: SpinnerType) -> Self {
        self.spinner_type = t;
        self
    }

    pub fn with_label(mut self, label: &str) -> Self {
        self.label = Some(label.to_string());
        self
    }

    pub fn with_color(mut self, color: &str) -> Self {
        self.color = Some(color.to_string());
        self
    }

    pub fn next_frame(&mut self) {
        let frames = self.spinner_type.frames();
        self.frame_index = (self.frame_index + 1) % frames.len();
    }

    pub fn current_frame(&self) -> &str {
        let frames = self.spinner_type.frames();
        frames[self.frame_index % frames.len()]
    }

    pub fn render(&self) -> String {
        let mut parts = Vec::new();

        if let Some(ref color) = self.color {
            parts.push(format!("\x1b[38;2;{}m", color));
        }

        parts.push(self.current_frame().to_string());

        if let Some(ref label) = self.label {
            parts.push(format!(" {}", label));
        }

        parts.push("\x1b[0m".to_string());
        parts.concat()
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Paint for Spinner {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let frame = self.current_frame();
        paint_text_with_bg(
            buffer,
            x,
            y,
            width.min(frame.len()),
            frame,
            DEFAULT_COLOR,
            DEFAULT_COLOR,
            Attr::NONE,
            DEFAULT_COLOR,
            clip,
        );
        if let Some(ref label) = self.label {
            let label_x = x + frame.chars().count() + 1;
            let label_w = width.saturating_sub(frame.chars().count() + 1);
            if label_w > 0 {
                paint_text_with_bg(
                    buffer,
                    label_x,
                    y,
                    label_w,
                    label,
                    DEFAULT_COLOR,
                    DEFAULT_COLOR,
                    Attr::NONE,
                    DEFAULT_COLOR,
                    clip,
                );
            }
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spinner_frames() {
        let mut spinner = Spinner::new().with_type(SpinnerType::Line);
        assert_eq!(spinner.current_frame(), "-");
        spinner.next_frame();
        assert_eq!(spinner.current_frame(), "\\");
        spinner.next_frame();
        assert_eq!(spinner.current_frame(), "|");
    }

    #[test]
    fn test_spinner_custom() {
        let spinner = Spinner::new().with_type(SpinnerType::Custom(vec!["A", "B", "C"]));
        assert_eq!(spinner.current_frame(), "A");
    }

    #[test]
    fn test_spinner_render() {
        let spinner = Spinner::new().with_label("Loading...");
        let rendered = spinner.render();
        assert!(rendered.contains("Loading..."));
    }
}
