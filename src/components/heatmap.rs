//! Heatmap component.

/// Heatmap component for matrix-like scalar visualization.
pub struct Heatmap {
    pub rows: Vec<Vec<f64>>,
}

impl Heatmap {
    pub fn new(rows: Vec<Vec<f64>>) -> Self {
        Self { rows }
    }

    pub fn render(&self) -> String {
        if self.rows.is_empty() {
            return String::new();
        }

        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for row in &self.rows {
            for v in row {
                min = min.min(*v);
                max = max.max(*v);
            }
        }
        let span = (max - min).max(1.0);

        self.rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|v| {
                        let t = (*v - min) / span;
                        if t < 0.2 {
                            '\u{00B7}'
                        } else if t < 0.4 {
                            '\u{2591}'
                        } else if t < 0.6 {
                            '\u{2592}'
                        } else if t < 0.8 {
                            '\u{2593}'
                        } else {
                            '\u{2588}'
                        }
                    })
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl crate::reconciler::paint::Paint for Heatmap {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        _width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        if self.rows.is_empty() {
            return;
        }
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for row in &self.rows {
            for v in row {
                min = min.min(*v);
                max = max.max(*v);
            }
        }
        let span = (max - min).max(1.0);
        let cold = crate::core::types::parse_color(Some("blue".to_string()));
        let hot = crate::core::types::parse_color(Some("red".to_string()));
        for (ri, row) in self.rows.iter().enumerate() {
            let cy = y + ri;
            for (ci, v) in row.iter().enumerate() {
                let cx = x + ci;
                if cy >= clip.y1 && cy < clip.y2 && cx >= clip.x1 && cx < clip.x2 {
                    let t = (v - min) / span;
                    let ch = if t < 0.2 {
                        '\u{00B7}'
                    } else if t < 0.4 {
                        '\u{2591}'
                    } else if t < 0.6 {
                        '\u{2592}'
                    } else if t < 0.8 {
                        '\u{2593}'
                    } else {
                        '\u{2588}'
                    };
                    let fg = if t < 0.5 { cold } else { hot };
                    buffer.set_cell_direct(
                        cx,
                        cy,
                        ch as u32,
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
        self.rows.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heatmap_render() {
        let h = Heatmap::new(vec![vec![0.0, 1.0], vec![2.0, 3.0]]);
        let out = h.render();
        assert_eq!(out.lines().count(), 2);
    }
}
