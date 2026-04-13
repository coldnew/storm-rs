//! LineChart component.

/// Lightweight line chart using braille-like plotting.
pub struct LineChart {
    pub values: Vec<f64>,
    pub width: usize,
}

impl LineChart {
    pub fn new(values: Vec<f64>) -> Self {
        Self { values, width: 40 }
    }

    pub fn width(mut self, width: usize) -> Self {
        self.width = width.max(2);
        self
    }

    pub fn render(&self) -> String {
        if self.values.is_empty() {
            return String::new();
        }

        let mut sampled = Vec::new();
        if self.values.len() <= self.width {
            sampled.extend_from_slice(&self.values);
        } else {
            for i in 0..self.width {
                let idx = i * self.values.len() / self.width;
                sampled.push(self.values[idx]);
            }
        }

        let min = sampled.iter().copied().fold(f64::INFINITY, f64::min);
        let max = sampled
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max)
            .max(min + 1.0);

        sampled
            .iter()
            .map(|v| {
                let t = (v - min) / (max - min);
                if t < 0.2 {
                    '\u{2581}'
                } else if t < 0.4 {
                    '\u{2582}'
                } else if t < 0.6 {
                    '\u{2584}'
                } else if t < 0.8 {
                    '\u{2586}'
                } else {
                    '\u{2588}'
                }
            })
            .collect()
    }
}

impl crate::reconciler::paint::Paint for LineChart {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        if self.values.is_empty() {
            return;
        }
        let mut sampled = Vec::new();
        if self.values.len() <= width {
            sampled.extend_from_slice(&self.values);
        } else {
            for i in 0..width {
                let idx = i * self.values.len() / width;
                sampled.push(self.values[idx]);
            }
        }
        let min = sampled.iter().copied().fold(f64::INFINITY, f64::min);
        let max = sampled
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max)
            .max(min + 1.0);
        let fg = crate::core::types::parse_color(Some("green".to_string()));
        for (i, v) in sampled.iter().enumerate() {
            let cx = x + i;
            if cx >= clip.x1 && cx < clip.x2 && y >= clip.y1 && y < clip.y2 {
                let t = (v - min) / (max - min);
                let ch = if t < 0.2 {
                    '\u{2581}'
                } else if t < 0.4 {
                    '\u{2582}'
                } else if t < 0.6 {
                    '\u{2584}'
                } else if t < 0.8 {
                    '\u{2586}'
                } else {
                    '\u{2588}'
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
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_chart_render() {
        let chart = LineChart::new(vec![1.0, 2.0, 3.0, 2.0, 4.0]);
        let out = chart.render();
        assert!(!out.is_empty());
    }
}
