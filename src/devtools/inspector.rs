//! Inspector for examining the render tree.

use std::collections::HashMap;

/// Inspector node information.
#[derive(Debug, Clone)]
pub struct InspectorNode {
    pub id: u64,
    pub tag: String,
    pub props: HashMap<String, String>,
    pub depth: usize,
    pub child_count: usize,
    pub width: usize,
    pub height: usize,
    pub x: usize,
    pub y: usize,
}

/// Inspector for examining the render tree.
pub struct Inspector {
    nodes: Vec<InspectorNode>,
    selected_id: Option<u64>,
    is_active: bool,
}

impl Inspector {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            selected_id: None,
            is_active: false,
        }
    }

    pub fn activate(&mut self) {
        self.is_active = true;
    }

    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.selected_id = None;
    }

    pub fn update_tree(&mut self, nodes: Vec<InspectorNode>) {
        self.nodes = nodes;
    }

    pub fn select_node(&mut self, id: u64) {
        if self.nodes.iter().any(|n| n.id == id) {
            self.selected_id = Some(id);
        }
    }

    pub fn selected_node(&self) -> Option<&InspectorNode> {
        self.selected_id
            .and_then(|id| self.nodes.iter().find(|n| n.id == id))
    }

    pub fn nodes_at_depth(&self, depth: usize) -> Vec<&InspectorNode> {
        self.nodes.iter().filter(|n| n.depth == depth).collect()
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_active(&self) -> bool {
        self.is_active
    }

    pub fn clear(&mut self) {
        self.nodes.clear();
        self.selected_id = None;
    }

    /// Generate a text representation of the tree.
    pub fn tree_text(&self) -> String {
        let mut output = String::new();
        for node in &self.nodes {
            let indent = "  ".repeat(node.depth);
            let selected = if self.selected_id == Some(node.id) {
                " > "
            } else {
                "   "
            };
            output.push_str(&format!(
                "{}{}{} ({}, {})\n",
                indent, selected, node.tag, node.width, node.height
            ));
        }
        output
    }
}

impl Default for Inspector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inspector_creation() {
        let inspector = Inspector::new();
        assert!(!inspector.is_active());
        assert_eq!(inspector.node_count(), 0);
    }

    #[test]
    fn test_inspector_activate() {
        let mut inspector = Inspector::new();
        inspector.activate();
        assert!(inspector.is_active());
    }

    #[test]
    fn test_inspector_update_tree() {
        let mut inspector = Inspector::new();
        inspector.update_tree(vec![InspectorNode {
            id: 1,
            tag: "Box".to_string(),
            props: HashMap::new(),
            depth: 0,
            child_count: 1,
            width: 80,
            height: 24,
            x: 0,
            y: 0,
        }]);
        assert_eq!(inspector.node_count(), 1);
    }

    #[test]
    fn test_inspector_select() {
        let mut inspector = Inspector::new();
        inspector.update_tree(vec![InspectorNode {
            id: 1,
            tag: "Box".to_string(),
            props: HashMap::new(),
            depth: 0,
            child_count: 0,
            width: 80,
            height: 24,
            x: 0,
            y: 0,
        }]);
        inspector.select_node(1);
        assert!(inspector.selected_node().is_some());
        assert_eq!(inspector.selected_node().unwrap().tag, "Box");
    }

    #[test]
    fn test_tree_text() {
        let mut inspector = Inspector::new();
        inspector.update_tree(vec![
            InspectorNode {
                id: 1,
                tag: "Box".to_string(),
                props: HashMap::new(),
                depth: 0,
                child_count: 1,
                width: 80,
                height: 24,
                x: 0,
                y: 0,
            },
            InspectorNode {
                id: 2,
                tag: "Text".to_string(),
                props: HashMap::new(),
                depth: 1,
                child_count: 0,
                width: 10,
                height: 1,
                x: 0,
                y: 0,
            },
        ]);
        let text = inspector.tree_text();
        assert!(text.contains("Box"));
        assert!(text.contains("Text"));
    }
}
