//! Canvas component.

use super::canvas_utils::{draw_hline, draw_vline};
use super::render_node::paint_node;
use super::types::{CanvasEdge, CanvasNode};

/// Canvas effect component for simple node/edge diagrams.
pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pub nodes: Vec<CanvasNode>,
    pub edges: Vec<CanvasEdge>,
    pub edge_reveal: f32,
    pub pan_x: isize,
    pub pan_y: isize,
    pub pulse_phase: f32,
    pub loop_edges: bool,
    pub reveal_speed: f32,
    pub repeat_count: Option<u32>,
    pub cycle_index: u32,
    pub yoyo: bool,
    pub reverse: bool,
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width: width.max(1),
            height: height.max(1),
            nodes: Vec::new(),
            edges: Vec::new(),
            edge_reveal: 1.0,
            pan_x: 0,
            pan_y: 0,
            pulse_phase: 0.0,
            loop_edges: false,
            reveal_speed: 1.0,
            repeat_count: Some(0),
            cycle_index: 0,
            yoyo: false,
            reverse: false,
        }
    }

    pub fn with_node(mut self, node: CanvasNode) -> Self {
        self.nodes.push(node);
        self
    }

    pub fn with_edge(mut self, edge: CanvasEdge) -> Self {
        self.edges.push(edge);
        self
    }

    pub fn edge_reveal(mut self, reveal: f32) -> Self {
        self.edge_reveal = reveal.clamp(0.0, 1.0);
        self
    }

    pub fn pan(mut self, x: isize, y: isize) -> Self {
        self.pan_x = x;
        self.pan_y = y;
        self
    }

    pub fn pulse_phase(mut self, phase: f32) -> Self {
        self.pulse_phase = phase.rem_euclid(1.0);
        self
    }

    pub fn loop_edges(mut self, enabled: bool) -> Self {
        self.loop_edges = enabled;
        if enabled {
            self.repeat_count = None;
        }
        self
    }

    pub fn reveal_speed(mut self, speed: f32) -> Self {
        self.reveal_speed = speed.max(0.01);
        self
    }

    pub fn repeat(mut self, repeat_count: u32) -> Self {
        self.repeat_count = Some(repeat_count);
        self
    }

    pub fn repeat_infinite(mut self, enabled: bool) -> Self {
        self.repeat_count = if enabled { None } else { Some(0) };
        self
    }

    pub fn yoyo(mut self, enabled: bool) -> Self {
        self.yoyo = enabled;
        self
    }

    pub fn tick(mut self, delta_phase: f32) -> Self {
        self = self.tick_by(delta_phase);
        self
    }

    pub fn tick_by(mut self, delta_phase: f32) -> Self {
        self.pulse_phase = (self.pulse_phase + delta_phase).rem_euclid(1.0);

        let step = delta_phase.max(0.0) * self.reveal_speed;
        let mut next = if self.reverse {
            self.edge_reveal - step
        } else {
            self.edge_reveal + step
        };

        if !(0.0..=1.0).contains(&next) {
            if self.can_advance_cycle() {
                self.cycle_index = self.cycle_index.saturating_add(1);
                if self.yoyo {
                    self.reverse = !self.reverse;
                    next = if self.reverse { 1.0 } else { 0.0 };
                } else {
                    next = next.rem_euclid(1.0);
                }
            } else {
                next = if self.reverse { 0.0 } else { 1.0 };
            }
        }

        self.edge_reveal = next.clamp(0.0, 1.0);
        self
    }

    fn can_advance_cycle(&self) -> bool {
        if self.loop_edges {
            return true;
        }
        match self.repeat_count {
            Some(r) => self.cycle_index < r,
            None => true,
        }
    }

    pub fn render(&self) -> String {
        let mut grid = vec![vec![' '; self.width]; self.height];

        let max_edges = ((self.edges.len() as f32) * self.edge_reveal).ceil() as usize;
        let endpoint = if self.pulse_phase < 0.5 { '●' } else { '◉' };

        for edge in self.edges.iter().take(max_edges.min(self.edges.len())) {
            let from = self.nodes.iter().find(|n| n.id == edge.from);
            let to = self.nodes.iter().find(|n| n.id == edge.to);
            if let (Some(a), Some(b)) = (from, to) {
                let ay = shifted(a.y, self.pan_y, self.height);
                let ax = shifted(a.x, self.pan_x, self.width);
                let by = shifted(b.y, self.pan_y, self.height);
                let bx = shifted(b.x, self.pan_x, self.width);

                if ay != by {
                    draw_vline(&mut grid, ax, ay, by, '│');
                }
                if ax != bx {
                    draw_hline(&mut grid, by, ax, bx, '─');
                }
                grid[by][bx] = endpoint;
            }
        }

        for node in &self.nodes {
            let shifted_node = CanvasNode::new(
                &node.id,
                &node.label,
                shifted(node.x, self.pan_x, self.width),
                shifted(node.y, self.pan_y, self.height),
            );
            paint_node(&mut grid, &shifted_node);
        }

        grid.into_iter()
            .map(|row| row.into_iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn shifted(value: usize, delta: isize, max: usize) -> usize {
    let v = value as isize + delta;
    if v < 0 {
        0
    } else {
        (v as usize).min(max.saturating_sub(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_canvas_node_and_edge_render() {
        let canvas = Canvas::new(20, 6)
            .with_node(CanvasNode::new("a", "A", 1, 1))
            .with_node(CanvasNode::new("b", "B", 10, 4))
            .with_edge(CanvasEdge::new("a", "b"));

        let out = canvas.render();
        assert!(out.contains('A'));
        assert!(out.contains('B'));
    }

    #[test]
    fn test_canvas_empty_render_dimensions() {
        let canvas = Canvas::new(5, 3);
        let out = canvas.render();
        assert_eq!(out.lines().count(), 3);
    }

    #[test]
    fn test_canvas_edge_reveal_hides_edges() {
        let canvas = Canvas::new(20, 6)
            .with_node(CanvasNode::new("a", "A", 1, 1))
            .with_node(CanvasNode::new("b", "B", 10, 4))
            .with_edge(CanvasEdge::new("a", "b"))
            .edge_reveal(0.0);
        let out = canvas.render();
        assert!(!out.contains('●'));
        assert!(!out.contains('◉'));
    }

    #[test]
    fn test_canvas_tick_loops_reveal() {
        let canvas = Canvas::new(10, 4)
            .loop_edges(true)
            .edge_reveal(0.9)
            .reveal_speed(1.0)
            .tick(0.3);
        assert!(canvas.edge_reveal < 0.3);
    }

    #[test]
    fn test_canvas_repeat_limit_stops() {
        let canvas = Canvas::new(10, 4)
            .edge_reveal(0.95)
            .reveal_speed(1.0)
            .repeat(0)
            .tick_by(0.2);
        assert_eq!(canvas.edge_reveal, 1.0);
    }

    #[test]
    fn test_canvas_yoyo_reverses() {
        let canvas = Canvas::new(10, 4)
            .edge_reveal(0.95)
            .reveal_speed(1.0)
            .repeat(2)
            .yoyo(true)
            .tick_by(0.2)
            .tick_by(0.1);
        assert_eq!(canvas.cycle_index, 1);
        assert!(canvas.edge_reveal < 1.0);
    }
}
