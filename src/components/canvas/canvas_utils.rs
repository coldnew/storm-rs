//! Canvas utility helpers.

/// Clamp coordinate into canvas bounds.
pub fn clamp_coord(value: usize, max: usize) -> usize {
    value.min(max.saturating_sub(1))
}

/// Draw a horizontal line on grid.
pub fn draw_hline(grid: &mut [Vec<char>], y: usize, x1: usize, x2: usize, ch: char) {
    if grid.is_empty() || y >= grid.len() {
        return;
    }
    let width = grid[0].len();
    if width == 0 {
        return;
    }
    let start = x1.min(x2).min(width - 1);
    let end = x1.max(x2).min(width - 1);
    for x in start..=end {
        grid[y][x] = ch;
    }
}

/// Draw a vertical line on grid.
pub fn draw_vline(grid: &mut [Vec<char>], x: usize, y1: usize, y2: usize, ch: char) {
    if grid.is_empty() {
        return;
    }
    let width = grid[0].len();
    if width == 0 || x >= width {
        return;
    }
    let start = y1.min(y2).min(grid.len() - 1);
    let end = y1.max(y2).min(grid.len() - 1);
    for row in grid.iter_mut().take(end + 1).skip(start) {
        row[x] = ch;
    }
}
