//! Canvas graph types.

/// Node rendered in a lightweight canvas graph.
#[derive(Debug, Clone)]
pub struct CanvasNode {
    pub id: String,
    pub label: String,
    pub x: usize,
    pub y: usize,
}

impl CanvasNode {
    pub fn new(id: &str, label: &str, x: usize, y: usize) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            x,
            y,
        }
    }
}

/// Directed edge between two canvas nodes.
#[derive(Debug, Clone)]
pub struct CanvasEdge {
    pub from: String,
    pub to: String,
}

impl CanvasEdge {
    pub fn new(from: &str, to: &str) -> Self {
        Self {
            from: from.to_string(),
            to: to.to_string(),
        }
    }
}
