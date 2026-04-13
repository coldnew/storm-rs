//! BarChart component.

/// Vertical bar chart renderer.
pub struct BarChart {
    pub values: Vec<f64>,
    pub max_height: usize,
    pub width: usize,
}

impl BarChart {
    pub fn new(values: Vec<f64>) -> Self {
        Self {
            values,
            max_height: 8,
            width: 2,
        }
    }

    pub fn max_height(mut self, height: usize) -> Self {
        self.max_height = height.max(1);
        self
    }

    pub fn width(mut self, width: usize) -> Self {
        self.width = width.max(1);
        self
    }

    pub fn render(&self) -> String {
        if self.values.is_empty() {
            return String::new();
        }

        let max = self
            .values
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max)
            .max(1.0);
        let scaled: Vec<usize> = self
            .values
            .iter()
            .map(|v| ((v.max(0.0) / max) * self.max_height as f64).round() as usize)
            .collect();

        let mut lines = Vec::with_capacity(self.max_height);
        for row in (1..=self.max_height).rev() {
            let mut line = String::new();
            for h in &scaled {
                if *h >= row {
                    line.push_str(&"\u{2588}".repeat(self.width));
                } else {
                    line.push_str(&" ".repeat(self.width));
                }
                line.push(' ');
            }
            lines.push(line.trim_end().to_string());
        }
        lines.join("\n")
    }
}

impl crate::reconciler::paint::Paint for BarChart {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        _width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        if self.values.is_empty() {
            return;
        }
        let max = self
            .values
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max)
            .max(1.0);
        let scaled: Vec<usize> = self
            .values
            .iter()
            .map(|v| ((v.max(0.0) / max) * self.max_height as f64).round() as usize)
            .collect();
        let fg = crate::core::types::parse_color(Some("cyan".to_string()));
        let empty_fg = crate::core::types::parse_color(Some("gray".to_string()));
        for row in 1..=self.max_height {
            let cy = y + self.max_height - row;
            let mut cx = x;
            for h in &scaled {
                for _ in 0..self.width {
                    if cy >= clip.y1 && cy < clip.y2 && cx >= clip.x1 && cx < clip.x2 {
                        let (ch, c_fg) = if *h >= row {
                            ('\u{2588}', fg)
                        } else {
                            (' ', empty_fg)
                        };
                        buffer.set_cell_direct(
                            cx,
                            cy,
                            ch as u32,
                            c_fg,
                            crate::core::types::DEFAULT_COLOR,
                            crate::core::types::Attr::NONE,
                            crate::core::types::DEFAULT_COLOR,
                        );
                    }
                    cx += 1;
                }
                cx += 1;
            }
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        self.max_height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bar_chart_render() {
        let chart = BarChart::new(vec![1.0, 3.0, 2.0]).max_height(4);
        let out = chart.render();
        assert!(out.contains('█'));
        assert_eq!(out.lines().count(), 4);
    }
}
