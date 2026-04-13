//! Progress bar component.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{paint_progress, paint_text_with_bg, ClipRect};

/// Progress bar style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressBarStyle {
    Solid,
    Gradient,
    Braille,
}

/// Progress bar component.
pub struct ProgressBar {
    pub value: f32,
    pub max: f32,
    pub width: usize,
    pub style: ProgressBarStyle,
    pub show_label: bool,
    pub color: Option<String>,
}

impl ProgressBar {
    pub fn new() -> Self {
        Self {
            value: 0.0,
            max: 100.0,
            width: 40,
            style: ProgressBarStyle::Solid,
            show_label: true,
            color: None,
        }
    }

    pub fn with_value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    pub fn with_max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    pub fn with_width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }

    pub fn with_style(mut self, style: ProgressBarStyle) -> Self {
        self.style = style;
        self
    }

    pub fn with_label(mut self, show: bool) -> Self {
        self.show_label = show;
        self
    }

    pub fn with_color(mut self, color: &str) -> Self {
        self.color = Some(color.to_string());
        self
    }

    pub fn percentage(&self) -> f32 {
        if self.max == 0.0 {
            0.0
        } else {
            (self.value / self.max).clamp(0.0, 1.0)
        }
    }

    pub fn render(&self) -> String {
        let pct = self.percentage();
        let filled = (pct * self.width as f32).round() as usize;
        let empty = self.width - filled;

        let mut parts = Vec::new();
        parts.push("[".to_string());

        if let Some(ref color) = self.color {
            parts.push(format!("\x1b[38;2;{}m", color));
        }

        parts.push("█".repeat(filled));

        if self.color.is_some() {
            parts.push("\x1b[0m".to_string());
        }

        parts.push("░".repeat(empty));
        parts.push("]".to_string());

        if self.show_label {
            parts.push(format!(" {:3.0}%", pct * 100.0));
        }

        parts.concat()
    }
}

impl Paint for ProgressBar {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let fill_fg = self
            .color
            .as_ref()
            .map(|c| parse_color(c.clone()))
            .unwrap_or(parse_color(Some("green".to_string())));
        let empty_fg = parse_color(Some("gray".to_string()));

        paint_progress(
            buffer,
            x,
            y,
            width,
            self.value as f64,
            self.max as f64,
            '█',
            '░',
            fill_fg,
            empty_fg,
            DEFAULT_COLOR,
            clip,
        );

        if self.show_label {
            let pct = self.percentage();
            let label = format!("{:3.0}%", pct * 100.0);
            let label_x = x + width + 1;
            paint_text_with_bg(
                buffer,
                label_x,
                y,
                label.len(),
                &label,
                DEFAULT_COLOR,
                DEFAULT_COLOR,
                Attr::NONE,
                DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}

impl Default for ProgressBar {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_progress_bar() {
        let bar = ProgressBar::new().with_value(50.0);
        let rendered = bar.render();
        assert!(rendered.contains("50%"));
        assert!(rendered.contains("["));
        assert!(rendered.contains("]"));
    }

    #[test]
    fn test_progress_bar_full() {
        let bar = ProgressBar::new().with_value(100.0);
        let rendered = bar.render();
        assert!(rendered.contains("100%"));
    }

    #[test]
    fn test_progress_bar_paint() {
        let bar = ProgressBar::new().with_value(60.0).with_width(20);
        let mut buf = ScreenBuffer::new(30, 1);
        let clip = ClipRect::full(30, 1);
        bar.paint(&mut buf, 0, 0, 20, &clip);
        assert_ne!(buf.get_code(0, 0), 0u32);
    }
}
