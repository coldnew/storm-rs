//! ScatterPlot component.

/// Scatter plot point.
#[derive(Debug, Clone, Copy)]
pub struct ScatterPoint {
    pub x: f64,
    pub y: f64,
}

/// Scatter plot component.
pub struct ScatterPlot {
    pub points: Vec<ScatterPoint>,
    pub width: usize,
    pub height: usize,
}

impl ScatterPlot {
    pub fn new(points: Vec<ScatterPoint>) -> Self {
        Self {
            points,
            width: 30,
            height: 8,
        }
    }

    pub fn size(mut self, width: usize, height: usize) -> Self {
        self.width = width.max(2);
        self.height = height.max(2);
        self
    }

    pub fn render(&self) -> String {
        if self.points.is_empty() {
            return String::new();
        }

        let min_x = self
            .points
            .iter()
            .map(|p| p.x)
            .fold(f64::INFINITY, f64::min);
        let max_x = self
            .points
            .iter()
            .map(|p| p.x)
            .fold(f64::NEG_INFINITY, f64::max)
            .max(min_x + 1.0);
        let min_y = self
            .points
            .iter()
            .map(|p| p.y)
            .fold(f64::INFINITY, f64::min);
        let max_y = self
            .points
            .iter()
            .map(|p| p.y)
            .fold(f64::NEG_INFINITY, f64::max)
            .max(min_y + 1.0);

        let mut grid = vec![vec![' '; self.width]; self.height];
        for p in &self.points {
            let nx = ((p.x - min_x) / (max_x - min_x) * (self.width as f64 - 1.0)).round() as usize;
            let ny =
                ((p.y - min_y) / (max_y - min_y) * (self.height as f64 - 1.0)).round() as usize;
            let row = self.height - 1 - ny.min(self.height - 1);
            let col = nx.min(self.width - 1);
            grid[row][col] = '•';
        }

        grid.into_iter()
            .map(|r| r.into_iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl crate::reconciler::paint::Paint for ScatterPlot {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        _width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        if self.points.is_empty() {
            return;
        }
        let min_x = self
            .points
            .iter()
            .map(|p| p.x)
            .fold(f64::INFINITY, f64::min);
        let max_x = self
            .points
            .iter()
            .map(|p| p.x)
            .fold(f64::NEG_INFINITY, f64::max)
            .max(min_x + 1.0);
        let min_y = self
            .points
            .iter()
            .map(|p| p.y)
            .fold(f64::INFINITY, f64::min);
        let max_y = self
            .points
            .iter()
            .map(|p| p.y)
            .fold(f64::NEG_INFINITY, f64::max)
            .max(min_y + 1.0);
        let fg = crate::core::types::parse_color(Some("green".to_string()));
        for p in &self.points {
            let nx = ((p.x - min_x) / (max_x - min_x) * (self.width as f64 - 1.0)).round() as usize;
            let ny =
                ((p.y - min_y) / (max_y - min_y) * (self.height as f64 - 1.0)).round() as usize;
            let row = self.height - 1 - ny.min(self.height - 1);
            let col = nx.min(self.width - 1);
            let cx = x + col;
            let cy = y + row;
            if cy >= clip.y1 && cy < clip.y2 && cx >= clip.x1 && cx < clip.x2 {
                buffer.set_cell_direct(
                    cx,
                    cy,
                    '\u{2022}' as u32,
                    fg,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::NONE,
                    crate::core::types::DEFAULT_COLOR,
                );
            }
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        self.height
    }
}
