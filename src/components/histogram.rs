//! Histogram component.

/// Histogram component that bins values and renders bars.
pub struct Histogram {
    pub values: Vec<f64>,
    pub bins: usize,
}

impl Histogram {
    pub fn new(values: Vec<f64>) -> Self {
        Self { values, bins: 8 }
    }

    pub fn bins(mut self, bins: usize) -> Self {
        self.bins = bins.max(1);
        self
    }

    pub fn render(&self) -> String {
        if self.values.is_empty() {
            return String::new();
        }

        let min = self.values.iter().copied().fold(f64::INFINITY, f64::min);
        let max = self
            .values
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        let span = (max - min).max(1.0);

        let mut counts = vec![0usize; self.bins];
        for v in &self.values {
            let mut idx = (((*v - min) / span) * self.bins as f64) as usize;
            if idx >= self.bins {
                idx = self.bins - 1;
            }
            counts[idx] += 1;
        }

        let max_count = counts.iter().copied().max().unwrap_or(1);
        counts
            .iter()
            .map(|c| {
                let width = ((20.0 * *c as f64) / max_count as f64).round() as usize;
                format!("{:>3} {}", c, "\u{2588}".repeat(width))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl crate::reconciler::paint::Paint for Histogram {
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
        let min = self.values.iter().copied().fold(f64::INFINITY, f64::min);
        let max = self
            .values
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        let span = (max - min).max(1.0);
        let mut counts = vec![0usize; self.bins];
        for v in &self.values {
            let mut idx = (((*v - min) / span) * self.bins as f64) as usize;
            if idx >= self.bins {
                idx = self.bins - 1;
            }
            counts[idx] += 1;
        }
        let max_count = counts.iter().copied().max().unwrap_or(1);
        let fg = crate::core::types::parse_color(Some("magenta".to_string()));
        let label_fg = crate::core::types::DEFAULT_COLOR;
        for (i, c) in counts.iter().enumerate() {
            let cy = y + i;
            if cy >= clip.y2 {
                break;
            }
            let label = format!("{:>3}", c);
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                cy,
                4,
                &label,
                label_fg,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            let bar_width = ((20.0 * *c as f64) / max_count as f64).round() as usize;
            for bx in 0..bar_width {
                let cx = x + 4 + bx;
                if cy >= clip.y1 && cy < clip.y2 && cx >= clip.x1 && cx < clip.x2 {
                    buffer.set_cell_direct(
                        cx,
                        cy,
                        '\u{2588}' as u32,
                        fg,
                        crate::core::types::DEFAULT_COLOR,
                        crate::core::types::Attr::NONE,
                        crate::core::types::DEFAULT_COLOR,
                    );
                }
            }
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        self.bins
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_histogram_render() {
        let hist = Histogram::new(vec![1.0, 1.1, 2.0, 2.2, 3.0]).bins(3);
        let out = hist.render();
        assert_eq!(out.lines().count(), 3);
    }
}
