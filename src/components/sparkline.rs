//! Sparkline component - mini line chart.

/// Sparkline component for inline data visualization.
pub struct Sparkline {
    pub data: Vec<f64>,
    pub width: usize,
    pub color: Option<String>,
    pub show_value: bool,
}

impl Sparkline {
    pub fn new(data: Vec<f64>) -> Self {
        Self {
            data,
            width: 20,
            color: None,
            show_value: false,
        }
    }

    pub fn with_width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }

    pub fn with_color(mut self, color: &str) -> Self {
        self.color = Some(color.to_string());
        self
    }

    pub fn with_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    pub fn render(&self) -> String {
        if self.data.is_empty() {
            return String::new();
        }

        let bars = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
        let min = self.data.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = self.data.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let range = max - min;

        let display_data: Vec<f64> = if self.data.len() > self.width {
            // Downsample
            let step = self.data.len() as f64 / self.width as f64;
            (0..self.width)
                .map(|i| {
                    let start = (i as f64 * step) as usize;
                    let end = ((i as f64 + 1.0) * step) as usize;
                    self.data[start..end.min(self.data.len())]
                        .iter()
                        .cloned()
                        .sum::<f64>()
                        / (end - start).max(1) as f64
                })
                .collect()
        } else {
            self.data.clone()
        };

        let mut parts = Vec::new();

        if let Some(ref color) = self.color {
            parts.push(format!("\x1b[38;2;{}m", color));
        }

        let sparkline: String = display_data
            .iter()
            .map(|&v| {
                if range == 0.0 {
                    bars[0]
                } else {
                    let idx = ((v - min) / range * (bars.len() - 1) as f64).round() as usize;
                    bars[idx.min(bars.len() - 1)]
                }
            })
            .collect();

        parts.push(sparkline);

        if self.show_value {
            if let Some(&last) = self.data.last() {
                parts.push(format!(" {:.1}", last));
            }
        }

        if self.color.is_some() {
            parts.push("\x1b[0m".to_string());
        }

        parts.concat()
    }
}

impl crate::reconciler::paint::Paint for Sparkline {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        if self.data.is_empty() {
            return;
        }

        let bars = [
            '\u{2581}', '\u{2582}', '\u{2583}', '\u{2584}', '\u{2585}', '\u{2586}', '\u{2587}',
            '\u{2588}',
        ];
        let min = self.data.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = self.data.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let range = max - min;

        let display_data: Vec<f64> = if self.data.len() > width {
            let step = self.data.len() as f64 / width as f64;
            (0..width)
                .map(|i| {
                    let start = (i as f64 * step) as usize;
                    let end = ((i as f64 + 1.0) * step) as usize;
                    self.data[start..end.min(self.data.len())]
                        .iter()
                        .cloned()
                        .sum::<f64>()
                        / (end - start).max(1) as f64
                })
                .collect()
        } else {
            self.data.clone()
        };

        let fg = if let Some(ref color) = self.color {
            crate::core::types::parse_color(Some(color.clone()))
        } else {
            crate::core::types::parse_color(Some("cyan".to_string()))
        };

        for (i, &v) in display_data.iter().enumerate() {
            let cx = x + i;
            if cx >= clip.x1 && cx < clip.x2 && y >= clip.y1 && y < clip.y2 {
                let ch = if range == 0.0 {
                    bars[0]
                } else {
                    let idx = ((v - min) / range * (bars.len() - 1) as f64).round() as usize;
                    bars[idx.min(bars.len() - 1)]
                };
                buffer.set_cell_direct(
                    cx,
                    y,
                    ch as u32,
                    fg,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::NONE,
                    crate::core::types::DEFAULT_COLOR,
                );
            }
        }

        if self.show_value {
            if let Some(&last) = self.data.last() {
                let label = format!("{:.1}", last);
                let label_start = x + display_data.len() + 1;
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    label_start,
                    y,
                    label.len(),
                    &label,
                    fg,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::NONE,
                    crate::core::types::DEFAULT_COLOR,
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
    fn test_sparkline_basic() {
        let spark = Sparkline::new(vec![1.0, 2.0, 3.0, 2.0, 4.0]);
        let rendered = spark.render();
        assert!(!rendered.is_empty());
        assert!(rendered.chars().any(|c| "▁▂▃▄▅▆▇█".contains(c)));
    }

    #[test]
    fn test_sparkline_empty() {
        let spark = Sparkline::new(vec![]);
        assert!(spark.render().is_empty());
    }

    #[test]
    fn test_sparkline_with_value() {
        let spark = Sparkline::new(vec![1.0, 2.0, 3.0]).with_value(true);
        let rendered = spark.render();
        assert!(rendered.contains("3.0"));
    }

    #[test]
    fn test_sparkline_downsample() {
        let data: Vec<f64> = (0..100).map(|i| i as f64).collect();
        let spark = Sparkline::new(data).with_width(10);
        let rendered = spark.render();
        assert_eq!(
            rendered.chars().filter(|c| "▁▂▃▄▅▆▇█".contains(*c)).count(),
            10
        );
    }
}
