//! Gauge component - circular/linear progress indicator.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{paint_progress, paint_text_with_bg, ClipRect};

/// Gauge style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GaugeStyle {
    Bar,
    Braille,
    Dots,
}

/// Gauge component for displaying a single metric.
pub struct Gauge {
    pub value: f64,
    pub max: f64,
    pub width: usize,
    pub style: GaugeStyle,
    pub show_label: bool,
    pub label: Option<String>,
    pub color: Option<String>,
}

impl Gauge {
    pub fn new(value: f64, max: f64) -> Self {
        Self {
            value,
            max,
            width: 30,
            style: GaugeStyle::Bar,
            show_label: true,
            label: None,
            color: None,
        }
    }

    pub fn with_width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }

    pub fn with_style(mut self, style: GaugeStyle) -> Self {
        self.style = style;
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

    pub fn percentage(&self) -> f64 {
        if self.max == 0.0 {
            0.0
        } else {
            (self.value / self.max).clamp(0.0, 1.0)
        }
    }

    pub fn render(&self) -> String {
        let pct = self.percentage();
        let mut parts = Vec::new();

        if let Some(ref color) = self.color {
            parts.push(format!("\x1b[38;2;{}m", color));
        }

        match self.style {
            GaugeStyle::Bar => {
                let filled = (pct * self.width as f64).round() as usize;
                let empty = self.width - filled;
                parts.push("[".to_string());
                parts.push("█".repeat(filled));
                parts.push("░".repeat(empty));
                parts.push("]".to_string());
            }
            GaugeStyle::Dots => {
                let filled = (pct * self.width as f64).round() as usize;
                let empty = self.width - filled;
                parts.push("●".repeat(filled));
                parts.push("○".repeat(empty));
            }
            GaugeStyle::Braille => {
                let filled = (pct * self.width as f64 * 2.0).round() as usize;
                let total = self.width * 2;
                let empty = total - filled;
                parts.push("⣿".repeat(filled / 8));
                if filled % 8 > 0 {
                    let braille_chars = ['⣀', '⣠', '⣴', '⣶', '⣷', '⣿'];
                    parts.push(braille_chars[filled % 8 - 1].to_string());
                }
                parts.push("⢀".repeat(empty / 8));
            }
        }

        if self.show_label {
            let label = self.label.as_deref().unwrap_or("");
            parts.push(format!(" {:5.1}% {}", pct * 100.0, label));
        }

        if self.color.is_some() {
            parts.push("\x1b[0m".to_string());
        }

        parts.concat()
    }
}

impl Paint for Gauge {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let fg = self
            .color
            .as_ref()
            .map(|c| parse_color(c.clone()))
            .unwrap_or(DEFAULT_COLOR);
        let gauge_w = if self.show_label {
            width.saturating_sub(8)
        } else {
            width
        };
        if gauge_w > 0 {
            paint_progress(
                buffer,
                x,
                y,
                gauge_w,
                self.value,
                self.max.max(1.0),
                '█',
                '░',
                fg,
                8,
                DEFAULT_COLOR,
                clip,
            );
        }
        if self.show_label {
            let label = format!("{:>5.1}%", self.percentage() * 100.0);
            paint_text_with_bg(
                buffer,
                x + gauge_w + 1,
                y,
                7,
                &label,
                fg,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gauge_basic() {
        let gauge = Gauge::new(50.0, 100.0);
        assert!((gauge.percentage() - 0.5).abs() < 0.001);

        let rendered = gauge.render();
        assert!(rendered.contains("50.0%"));
    }

    #[test]
    fn test_gauge_full() {
        let gauge = Gauge::new(100.0, 100.0);
        assert!((gauge.percentage() - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_gauge_styles() {
        let bar = Gauge::new(50.0, 100.0).with_style(GaugeStyle::Bar);
        assert!(bar.render().contains("█"));

        let dots = Gauge::new(50.0, 100.0).with_style(GaugeStyle::Dots);
        assert!(dots.render().contains("●"));
    }
}
