//! Braille canvas for sub-character terminal rendering.

const BRAILLE_BITS: [[u8; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];

pub const BRAILLE_BASE: u32 = 0x2800;

/// A canvas that uses braille characters for 2x4 sub-pixel resolution per cell.
pub struct BrailleCanvas {
    pub cols: usize,
    pub rows: usize,
    pub px_width: usize,
    pub px_height: usize,
    grid: Vec<u8>,
    colors: Vec<Option<String>>,
}

impl BrailleCanvas {
    pub fn new(cols: usize, rows: usize) -> Self {
        let len = cols * rows;
        Self {
            cols,
            rows,
            px_width: cols * 2,
            px_height: rows * 4,
            grid: vec![0u8; len],
            colors: vec![None; len],
        }
    }

    fn idx(&self, col: usize, row: usize) -> usize {
        row * self.cols + col
    }

    /// Set a single sub-pixel dot at pixel coordinates.
    pub fn set(&mut self, px: usize, py: usize, color: Option<&str>) {
        if px >= self.px_width || py >= self.px_height {
            return;
        }
        let col = px / 2;
        let row = py / 4;
        let dx = px % 2;
        let dy = py % 4;
        let idx = self.idx(col, row);
        self.grid[idx] |= BRAILLE_BITS[dx][dy];
        if let Some(c) = color {
            self.colors[idx] = Some(c.to_string());
        }
    }

    /// Draw a line between two pixel coordinates using Bresenham's algorithm.
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: Option<&str>) {
        let mut ix0 = x0;
        let mut iy0 = y0;
        let ix1 = x1;
        let iy1 = y1;

        let dx = (ix1 - ix0).abs();
        let dy = (iy1 - iy0).abs();
        let sx: i32 = if ix0 < ix1 { 1 } else { -1 };
        let sy: i32 = if iy0 < iy1 { 1 } else { -1 };
        let mut err = dx - dy;

        loop {
            if ix0 >= 0 && iy0 >= 0 {
                self.set(ix0 as usize, iy0 as usize, color);
            }

            if ix0 == ix1 && iy0 == iy1 {
                break;
            }

            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                ix0 += sx;
            }
            if e2 < dx {
                err += dx;
                iy0 += sy;
            }
        }
    }

    /// Fill all pixels below a given y coordinate in a column (for area charts).
    pub fn fill_below(&mut self, px: usize, py: usize, color: Option<&str>) {
        for y in py..self.px_height {
            self.set(px, y, color);
        }
    }

    /// Get the braille character at cell (col, row).
    pub fn get_char(&self, col: usize, row: usize) -> char {
        if col >= self.cols || row >= self.rows {
            return ' ';
        }
        char::from_u32(BRAILLE_BASE + self.grid[self.idx(col, row)] as u32).unwrap_or(' ')
    }

    /// Get the color at cell (col, row).
    pub fn get_color(&self, col: usize, row: usize) -> Option<&str> {
        if col >= self.cols || row >= self.rows {
            return None;
        }
        self.colors[self.idx(col, row)].as_deref()
    }

    /// Render the canvas to an array of strings, one per cell row.
    pub fn render(&self) -> Vec<String> {
        let mut lines = Vec::with_capacity(self.rows);
        for r in 0..self.rows {
            let mut line = String::with_capacity(self.cols);
            for c in 0..self.cols {
                let bits = self.grid[self.idx(c, r)];
                let ch = char::from_u32(BRAILLE_BASE + bits as u32).unwrap_or(' ');
                line.push(ch);
            }
            lines.push(line);
        }
        lines
    }

    /// Clear the canvas, resetting all dots and colors.
    pub fn clear(&mut self) {
        self.grid.fill(0);
        for c in &mut self.colors {
            *c = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_braille_canvas_new() {
        let canvas = BrailleCanvas::new(10, 5);
        assert_eq!(canvas.px_width, 20);
        assert_eq!(canvas.px_height, 20);
    }

    #[test]
    fn test_braille_canvas_set_and_get() {
        let mut canvas = BrailleCanvas::new(5, 5);
        canvas.set(0, 0, None);
        let ch = canvas.get_char(0, 0);
        assert_ne!(ch, ' ');
    }

    #[test]
    fn test_braille_canvas_render() {
        let canvas = BrailleCanvas::new(5, 5);
        let lines = canvas.render();
        assert_eq!(lines.len(), 5);
        for line in &lines {
            assert_eq!(line.chars().filter(|c| *c != '\u{2800}').count(), 0);
        }
    }

    #[test]
    fn test_braille_canvas_line() {
        let mut canvas = BrailleCanvas::new(10, 5);
        canvas.line(0, 0, 19, 19, None);
        let lines = canvas.render();
        assert!(lines.iter().any(|l| l.chars().any(|c| c != '\u{2800}')));
    }

    #[test]
    fn test_braille_canvas_clear() {
        let mut canvas = BrailleCanvas::new(5, 5);
        canvas.set(0, 0, Some("#FF0000"));
        canvas.clear();
        let ch = canvas.get_char(0, 0);
        assert_eq!(ch, '\u{2800}');
        assert!(canvas.get_color(0, 0).is_none());
    }
}
