//! Divider component - visual separator.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{paint_hline, ClipRect};

/// Divider style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DividerStyle {
    Solid,
    Dashed,
    Dotted,
    Double,
}

/// Divider component for visual separation.
pub struct Divider {
    pub style: DividerStyle,
    pub width: usize,
    pub color: Option<String>,
}

impl Divider {
    pub fn new() -> Self {
        Self {
            style: DividerStyle::Solid,
            width: 80,
            color: None,
        }
    }

    pub fn with_style(mut self, style: DividerStyle) -> Self {
        self.style = style;
        self
    }

    pub fn with_width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }

    pub fn with_color(mut self, color: &str) -> Self {
        self.color = Some(color.to_string());
        self
    }

    pub fn render(&self) -> String {
        let mut parts = Vec::new();

        if let Some(ref color) = self.color {
            parts.push(format!("\x1b[38;2;{}m", color));
        }

        let line = match self.style {
            DividerStyle::Solid => "─".repeat(self.width),
            DividerStyle::Dashed => "- - ".repeat(self.width / 4 + 1)[..self.width].to_string(),
            DividerStyle::Dotted => "· ".repeat(self.width / 2 + 1)[..self.width].to_string(),
            DividerStyle::Double => "═".repeat(self.width),
        };

        parts.push(line);
        parts.push("\x1b[0m".to_string());
        parts.concat()
    }

    fn line_char(&self) -> char {
        match self.style {
            DividerStyle::Solid => '─',
            DividerStyle::Dashed => '╌',
            DividerStyle::Dotted => '┄',
            DividerStyle::Double => '═',
        }
    }
}

impl Paint for Divider {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let fg = self
            .color
            .as_ref()
            .map(|c| parse_color(c.clone()))
            .unwrap_or(parse_color(Some("gray".to_string())));
        let ch = self.line_char();
        paint_hline(buffer, y, x, x + width - 1, ch, fg, DEFAULT_COLOR, clip);
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}

impl Default for Divider {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_divider_solid() {
        let divider = Divider::new().with_width(10);
        let rendered = divider.render();
        assert_eq!(rendered.replace("\x1b[0m", ""), "──────────");
    }

    #[test]
    fn test_divider_double() {
        let divider = Divider::new()
            .with_style(DividerStyle::Double)
            .with_width(5);
        let rendered = divider.render();
        assert!(rendered.contains("═════"));
    }

    #[test]
    fn test_divider_paint_to_buffer() {
        let divider = Divider::new().with_width(20);
        let mut buf = ScreenBuffer::new(20, 1);
        let clip = ClipRect::full(20, 1);
        divider.paint(&mut buf, 0, 0, 20, &clip);
        assert_ne!(buf.get_code(0, 0), 0u32);
    }
}
