//! Node rendering helper for canvas.

use super::types::CanvasNode;

/// Paint a node label onto the canvas grid.
pub fn paint_node(grid: &mut [Vec<char>], node: &CanvasNode) {
    if grid.is_empty() {
        return;
    }
    let height = grid.len();
    let width = grid[0].len();
    if width == 0 {
        return;
    }

    let y = node.y.min(height - 1);
    let mut x = node.x.min(width - 1);
    for ch in node.label.chars() {
        if x >= width {
            break;
        }
        grid[y][x] = ch;
        x += 1;
    }
}
