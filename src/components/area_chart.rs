//! AreaChart component.

/// Area chart rendered as block-height sparkline.
pub struct AreaChart {
    pub values: Vec<f64>,
    pub width: usize,
}

impl AreaChart {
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

        let sampled = sample_to_width(&self.values, self.width);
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
                    '▁'
                } else if t < 0.4 {
                    '▂'
                } else if t < 0.6 {
                    '▃'
                } else if t < 0.8 {
                    '▄'
                } else {
                    '█'
                }
            })
            .collect()
    }
}

fn sample_to_width(values: &[f64], width: usize) -> Vec<f64> {
    if values.len() <= width {
        return values.to_vec();
    }
    (0..width)
        .map(|i| {
            let idx = i * values.len() / width;
            values[idx]
        })
        .collect()
}

impl crate::reconciler::paint::Paint for AreaChart {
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
        let sampled = sample_to_width(&self.values, width);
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
                    '\u{2583}'
                } else if t < 0.8 {
                    '\u{2584}'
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
