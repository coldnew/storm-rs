//! Tree component - hierarchical data display.

/// Tree node in the tree component.
#[derive(Debug, Clone)]
pub struct TreeNode {
    pub label: String,
    pub children: Vec<TreeNode>,
    pub is_expanded: bool,
    pub icon: Option<String>,
}

impl TreeNode {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            children: Vec::new(),
            is_expanded: true,
            icon: None,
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

    pub fn with_icon(mut self, icon: &str) -> Self {
        self.icon = Some(icon.to_string());
        self
    }

    pub fn with_expanded(mut self, expanded: bool) -> Self {
        self.is_expanded = expanded;
        self
    }

    pub fn toggle(&mut self) {
        self.is_expanded = !self.is_expanded;
    }

    pub fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }
}

/// Tree component for hierarchical data.
pub struct Tree {
    pub root: TreeNode,
    pub show_lines: bool,
    pub indent_size: usize,
}

impl Tree {
    pub fn new(root: TreeNode) -> Self {
        Self {
            root,
            show_lines: true,
            indent_size: 2,
        }
    }

    pub fn with_lines(mut self, show: bool) -> Self {
        self.show_lines = show;
        self
    }

    pub fn with_indent(mut self, size: usize) -> Self {
        self.indent_size = size;
        self
    }

    pub fn render(&self) -> String {
        let mut output = String::new();
        self.render_node(&self.root, &mut output, "", true);
        output
    }

    fn render_node(&self, node: &TreeNode, output: &mut String, prefix: &str, is_last: bool) {
        let connector = if self.show_lines {
            if is_last {
                "└─ "
            } else {
                "├─ "
            }
        } else {
            ""
        };

        let icon = node
            .icon
            .as_deref()
            .unwrap_or(if node.is_leaf() { " " } else { "▸" });

        output.push_str(&format!("{}{}{} {}\n", prefix, connector, icon, node.label));

        if node.is_expanded && !node.is_leaf() {
            let child_prefix = if self.show_lines {
                format!("{}{}  ", prefix, if is_last { "   " } else { "│ " })
            } else {
                format!("{}{}", prefix, " ".repeat(self.indent_size))
            };

            for (i, child) in node.children.iter().enumerate() {
                let is_last_child = i == node.children.len() - 1;
                self.render_node(child, output, &child_prefix, is_last_child);
            }
        }
    }

    pub fn total_nodes(&self) -> usize {
        fn count(node: &TreeNode) -> usize {
            1 + node.children.iter().map(count).sum::<usize>()
        }
        count(&self.root)
    }

    pub fn depth(&self) -> usize {
        fn depth(node: &TreeNode) -> usize {
            if node.children.is_empty() {
                0
            } else {
                1 + node.children.iter().map(depth).max().unwrap_or(0)
            }
        }
        depth(&self.root)
    }
}

impl crate::reconciler::paint::Paint for Tree {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let fg = crate::core::types::DEFAULT_COLOR;
        let mut row = 0usize;
        self.paint_node(buffer, &self.root, x, y, width, clip, fg, &mut row, true);
    }

    fn natural_height(&self, width: usize) -> usize {
        self.count_visible_rows(&self.root, width)
    }
}

impl Tree {
    fn paint_node(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        node: &TreeNode,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
        fg: i32,
        row: &mut usize,
        is_last: bool,
    ) {
        let cy = y + *row;
        if cy < clip.y2 {
            let connector = if self.show_lines {
                if is_last {
                    "\u{2514}\u{2500} "
                } else {
                    "\u{251C}\u{2500} "
                }
            } else {
                ""
            };
            let icon =
                node.icon
                    .as_deref()
                    .unwrap_or(if node.is_leaf() { " " } else { "\u{25B8}" });
            let line = format!("{}{} {}", connector, icon, node.label);
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                cy,
                width,
                &line,
                fg,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
        }
        *row += 1;

        if node.is_expanded && !node.is_leaf() {
            for (i, child) in node.children.iter().enumerate() {
                let is_last_child = i == node.children.len() - 1;
                self.paint_node(
                    buffer,
                    child,
                    x + self.indent_size,
                    y,
                    width,
                    clip,
                    fg,
                    row,
                    is_last_child,
                );
            }
        }
    }

    fn count_visible_rows(&self, node: &TreeNode, _width: usize) -> usize {
        let mut count = 1;
        if node.is_expanded && !node.is_leaf() {
            for child in &node.children {
                count += self.count_visible_rows(child, _width);
            }
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tree_basic() {
        let root = TreeNode::new("Root")
            .with_child(TreeNode::new("Child 1"))
            .with_child(TreeNode::new("Child 2"));

        let tree = Tree::new(root);
        assert_eq!(tree.total_nodes(), 3);
        assert_eq!(tree.depth(), 1);

        let rendered = tree.render();
        assert!(rendered.contains("Root"));
        assert!(rendered.contains("Child 1"));
    }

    #[test]
    fn test_tree_nested() {
        let root = TreeNode::new("Root")
            .with_child(TreeNode::new("Parent").with_child(TreeNode::new("Grandchild")));

        let tree = Tree::new(root);
        assert_eq!(tree.total_nodes(), 3);
        assert_eq!(tree.depth(), 2);
    }

    #[test]
    fn test_tree_collapse() {
        let mut parent = TreeNode::new("Parent")
            .with_child(TreeNode::new("Child"))
            .with_expanded(false);

        parent.toggle();
        assert!(parent.is_expanded);
    }
}
