//! Operation tree widget for displaying hierarchical operations.

/// Tree action type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeAction {
    Run,
    Success,
    Failed,
    Pending,
    Cancelled,
}

/// Tree node in the operation tree.
#[derive(Debug, Clone)]
pub struct TreeNode {
    pub label: String,
    pub action: TreeAction,
    pub duration_ms: Option<u64>,
    pub children: Vec<TreeNode>,
    pub is_expanded: bool,
}

impl TreeNode {
    pub fn new(label: &str, action: TreeAction) -> Self {
        Self {
            label: label.to_string(),
            action,
            duration_ms: None,
            children: Vec::new(),
            is_expanded: true,
        }
    }

    pub fn with_child(mut self, child: TreeNode) -> Self {
        self.children.push(child);
        self
    }

    pub fn with_children(mut self, children: Vec<TreeNode>) -> Self {
        self.children = children;
        self
    }

    pub fn with_duration(mut self, ms: u64) -> Self {
        self.duration_ms = Some(ms);
        self
    }

    pub fn with_expanded(mut self, expanded: bool) -> Self {
        self.is_expanded = expanded;
        self
    }

    pub fn action_icon(&self) -> &str {
        match self.action {
            TreeAction::Run => "▶",
            TreeAction::Success => "✓",
            TreeAction::Failed => "✗",
            TreeAction::Pending => "○",
            TreeAction::Cancelled => "⊘",
        }
    }

    pub fn action_color(&self) -> &str {
        match self.action {
            TreeAction::Run => "#82AAFF",
            TreeAction::Success => "#34D399",
            TreeAction::Failed => "#F87171",
            TreeAction::Pending => "#505050",
            TreeAction::Cancelled => "#333333",
        }
    }
}

/// Operation tree widget.
pub struct OperationTree {
    pub root: TreeNode,
    pub max_depth: Option<usize>,
    pub show_durations: bool,
}

impl OperationTree {
    pub fn new(root: TreeNode) -> Self {
        Self {
            root,
            max_depth: None,
            show_durations: true,
        }
    }

    pub fn with_max_depth(mut self, depth: usize) -> Self {
        self.max_depth = Some(depth);
        self
    }

    pub fn with_durations(mut self, show: bool) -> Self {
        self.show_durations = show;
        self
    }

    pub fn render(&self) -> String {
        let mut output = String::new();
        self.render_node(&self.root, &mut output, 0, 0);
        output
    }

    fn render_node(&self, node: &TreeNode, output: &mut String, depth: usize, max_depth: usize) {
        if let Some(md) = self.max_depth {
            if depth >= md {
                return;
            }
        }

        let indent = "  ".repeat(depth);
        let prefix = if depth > 0 { "├─ " } else { "" };

        output.push_str(&format!(
            "{}{}{} {}",
            indent,
            prefix,
            node.action_icon(),
            node.label
        ));

        if self.show_durations {
            if let Some(ms) = node.duration_ms {
                output.push_str(&format!(" ({:.1}ms)", ms as f64));
            }
        }

        output.push('\n');

        if node.is_expanded {
            for child in &node.children {
                self.render_node(child, output, depth + 1, max_depth);
            }
        }
    }

    pub fn total_nodes(&self) -> usize {
        fn count(node: &TreeNode) -> usize {
            1 + node.children.iter().map(count).sum::<usize>()
        }
        count(&self.root)
    }

    pub fn status_summary(&self) -> (usize, usize, usize) {
        let mut success = 0;
        let mut failed = 0;
        let mut pending = 0;

        fn traverse(node: &TreeNode, s: &mut usize, f: &mut usize, p: &mut usize) {
            match node.action {
                TreeAction::Success => *s += 1,
                TreeAction::Failed => *f += 1,
                TreeAction::Pending => *p += 1,
                _ => {}
            }
            for child in &node.children {
                traverse(child, s, f, p);
            }
        }

        traverse(&self.root, &mut success, &mut failed, &mut pending);
        (success, failed, pending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tree_node() {
        let node = TreeNode::new("test", TreeAction::Success)
            .with_duration(150)
            .with_child(TreeNode::new("sub", TreeAction::Run));

        assert_eq!(node.action_icon(), "✓");
        assert_eq!(node.children.len(), 1);
    }

    #[test]
    fn test_operation_tree() {
        let root = TreeNode::new("Root", TreeAction::Run)
            .with_child(TreeNode::new("Step 1", TreeAction::Success))
            .with_child(TreeNode::new("Step 2", TreeAction::Pending));

        let tree = OperationTree::new(root);
        assert_eq!(tree.total_nodes(), 3);

        let (success, failed, pending) = tree.status_summary();
        assert_eq!(success, 1);
        assert_eq!(pending, 1);
        assert_eq!(failed, 0);

        let rendered = tree.render();
        assert!(rendered.contains("Root"));
        assert!(rendered.contains("Step 1"));
    }
}
