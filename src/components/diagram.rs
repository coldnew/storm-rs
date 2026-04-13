//! Diagram component.

use std::collections::HashSet;

/// Diagram layout direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagramLayout {
    Vertical,
    Horizontal,
}

/// Diagram node.
#[derive(Debug, Clone)]
pub struct DiagramNode {
    pub id: String,
    pub label: String,
}

impl DiagramNode {
    pub fn new(id: &str, label: &str) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
        }
    }
}

/// Diagram edge.
#[derive(Debug, Clone)]
pub struct DiagramEdge {
    pub from: String,
    pub to: String,
}

impl DiagramEdge {
    pub fn new(from: &str, to: &str) -> Self {
        Self {
            from: from.to_string(),
            to: to.to_string(),
        }
    }
}

/// Diagram component.
pub struct Diagram {
    pub nodes: Vec<DiagramNode>,
    pub edges: Vec<DiagramEdge>,
    pub selected_node: Option<String>,
    pub selected_edge: Option<(String, String)>,
    pub layout: DiagramLayout,
    pub collapsed_nodes: HashSet<String>,
    pub edge_reveal: f32,
    pub pulse_phase: f32,
    pub pulse_speed: f32,
    pub repeat_count: Option<u32>,
    pub cycle_index: u32,
    pub yoyo: bool,
}

impl Diagram {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            edges: Vec::new(),
            selected_node: None,
            selected_edge: None,
            layout: DiagramLayout::Vertical,
            collapsed_nodes: HashSet::new(),
            edge_reveal: 1.0,
            pulse_phase: 0.0,
            pulse_speed: 0.2,
            repeat_count: Some(0),
            cycle_index: 0,
            yoyo: false,
        }
    }

    pub fn with_node(mut self, node: DiagramNode) -> Self {
        self.nodes.push(node);
        self
    }

    pub fn with_edge(mut self, edge: DiagramEdge) -> Self {
        self.edges.push(edge);
        self
    }

    pub fn layout(mut self, layout: DiagramLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn selected_node(mut self, node_id: &str) -> Self {
        self.selected_node = Some(node_id.to_string());
        self
    }

    pub fn selected_edge(mut self, from: &str, to: &str) -> Self {
        self.selected_edge = Some((from.to_string(), to.to_string()));
        self
    }

    pub fn collapse_node(mut self, node_id: &str) -> Self {
        self.collapsed_nodes.insert(node_id.to_string());
        self
    }

    pub fn edge_reveal(mut self, reveal: f32) -> Self {
        self.edge_reveal = reveal.clamp(0.0, 1.0);
        self
    }

    pub fn pulse_phase(mut self, pulse_phase: f32) -> Self {
        self.pulse_phase = pulse_phase.rem_euclid(1.0);
        self
    }

    pub fn pulse_speed(mut self, pulse_speed: f32) -> Self {
        self.pulse_speed = pulse_speed.max(0.0);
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

    pub fn yoyo(mut self, yoyo: bool) -> Self {
        self.yoyo = yoyo;
        self
    }

    pub fn tick(mut self, delta: f32) -> Self {
        let step = (delta * self.pulse_speed).max(0.0);
        if self.yoyo && self.cycle_index % 2 == 1 {
            self.pulse_phase -= step;
            if self.pulse_phase < 0.0 {
                if self.can_advance_cycle() {
                    self.cycle_index = self.cycle_index.saturating_add(1);
                    self.pulse_phase = 0.0;
                } else {
                    self.pulse_phase = 0.0;
                }
            }
        } else {
            self.pulse_phase += step;
            if self.pulse_phase >= 1.0 {
                if self.can_advance_cycle() {
                    self.cycle_index = self.cycle_index.saturating_add(1);
                    self.pulse_phase = self.pulse_phase.rem_euclid(1.0);
                } else {
                    self.pulse_phase = 1.0;
                }
            }
        }
        self
    }

    fn can_advance_cycle(&self) -> bool {
        match self.repeat_count {
            Some(r) => self.cycle_index < r,
            None => true,
        }
    }

    pub fn render(&self) -> String {
        let mut out = Vec::new();
        for node in &self.nodes {
            let marker = if self.selected_node.as_deref() == Some(node.id.as_str()) {
                if self.pulse_phase > 0.5 {
                    "✦"
                } else {
                    "*"
                }
            } else {
                " "
            };
            let collapsed = if self.collapsed_nodes.contains(&node.id) {
                " (collapsed)"
            } else {
                ""
            };
            out.push(format!(
                "{}[{}] {}{}",
                marker, node.id, node.label, collapsed
            ));
        }
        if !self.edges.is_empty() {
            out.push("-- edges --".to_string());
            let max_visible = ((self.edges.len() as f32) * self.edge_reveal).ceil() as usize;
            let mut visible_count = 0usize;
            for edge in &self.edges {
                if self.collapsed_nodes.contains(&edge.from)
                    || self.collapsed_nodes.contains(&edge.to)
                {
                    continue;
                }

                if visible_count >= max_visible {
                    continue;
                }
                visible_count += 1;

                let sep = match self.layout {
                    DiagramLayout::Vertical => "->",
                    DiagramLayout::Horizontal => "=>",
                };
                let selected = self
                    .selected_edge
                    .as_ref()
                    .map(|(f, t)| f == &edge.from && t == &edge.to)
                    .unwrap_or(false);
                if selected {
                    out.push(format!("*{} {} {}", edge.from, sep, edge.to));
                } else {
                    out.push(format!(" {} {} {}", edge.from, sep, edge.to));
                }
            }
        }
        out.join("\n")
    }
}

impl Default for Diagram {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::reconciler::paint::Paint for Diagram {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let rendered = self.render();
        let plain = strip_ansi(&rendered);
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            width,
            &plain,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        let rendered = self.render();
        let plain = strip_ansi(&rendered);
        plain.lines().count().max(1)
    }
}

fn strip_ansi(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            i += 2;
            while i < bytes.len() && !bytes[i].is_ascii_alphabetic() {
                i += 1;
            }
            if i < bytes.len() {
                i += 1;
            }
        } else {
            result.push(bytes[i] as char);
            i += 1;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diagram_selection_and_layout() {
        let d = Diagram::new()
            .with_node(DiagramNode::new("a", "A"))
            .with_node(DiagramNode::new("b", "B"))
            .with_edge(DiagramEdge::new("a", "b"))
            .layout(DiagramLayout::Horizontal)
            .selected_node("a")
            .selected_edge("a", "b");
        let out = d.render();
        assert!(out.contains("*[a]"));
        assert!(out.contains("a => b"));
    }

    #[test]
    fn test_diagram_collapse_node_hides_edge() {
        let d = Diagram::new()
            .with_node(DiagramNode::new("a", "A"))
            .with_node(DiagramNode::new("b", "B"))
            .with_edge(DiagramEdge::new("a", "b"))
            .collapse_node("a");
        let out = d.render();
        assert!(!out.contains("a -> b"));
    }

    #[test]
    fn test_diagram_edge_reveal_limits_edges() {
        let d = Diagram::new()
            .with_node(DiagramNode::new("a", "A"))
            .with_node(DiagramNode::new("b", "B"))
            .with_node(DiagramNode::new("c", "C"))
            .with_edge(DiagramEdge::new("a", "b"))
            .with_edge(DiagramEdge::new("b", "c"))
            .edge_reveal(0.5);
        let out = d.render();
        assert!(out.contains("a -> b"));
        assert!(!out.contains("b -> c"));
    }

    #[test]
    fn test_diagram_repeat_limit_stops_phase() {
        let d = Diagram::new()
            .pulse_phase(0.95)
            .pulse_speed(1.0)
            .repeat(0)
            .tick(0.2);
        assert_eq!(d.pulse_phase, 1.0);
    }
}
