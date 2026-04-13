//! DirectoryTree component.

use std::collections::HashSet;

/// Directory tree node.
#[derive(Debug, Clone)]
pub struct DirectoryNode {
    pub name: String,
    pub is_dir: bool,
    pub children: Vec<DirectoryNode>,
}

impl DirectoryNode {
    pub fn dir(name: &str) -> Self {
        Self {
            name: name.to_string(),
            is_dir: true,
            children: Vec::new(),
        }
    }

    pub fn file(name: &str) -> Self {
        Self {
            name: name.to_string(),
            is_dir: false,
            children: Vec::new(),
        }
    }

    pub fn with_child(mut self, child: DirectoryNode) -> Self {
        self.children.push(child);
        self
    }
}

/// Directory tree component.
pub struct DirectoryTree {
    pub root: DirectoryNode,
    pub expanded: HashSet<String>,
    pub selected_path: Option<String>,
    pub show_hidden: bool,
    pub filter_query: Option<String>,
}

impl DirectoryTree {
    pub fn new(root: DirectoryNode) -> Self {
        let mut expanded = HashSet::new();
        expanded.insert(root.name.clone());
        Self {
            root,
            expanded,
            selected_path: None,
            show_hidden: true,
            filter_query: None,
        }
    }

    pub fn expand_path(mut self, path: &str) -> Self {
        self.expanded.insert(path.to_string());
        self
    }

    pub fn collapse_path(mut self, path: &str) -> Self {
        self.expanded.remove(path);
        self
    }

    pub fn selected_path(mut self, path: &str) -> Self {
        self.selected_path = Some(path.to_string());
        self
    }

    pub fn show_hidden(mut self, show: bool) -> Self {
        self.show_hidden = show;
        self
    }

    pub fn with_filter(mut self, query: &str) -> Self {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            self.filter_query = None;
        } else {
            self.filter_query = Some(trimmed.to_lowercase());
        }
        self
    }

    fn node_matches(&self, path: &str, name: &str, children: &[DirectoryNode]) -> bool {
        if !self.show_hidden && name.starts_with('.') {
            return false;
        }

        let Some(query) = &self.filter_query else {
            return true;
        };

        if name.to_lowercase().contains(query) || path.to_lowercase().contains(query) {
            return true;
        }

        children.iter().any(|child| {
            let child_path = format!("{}/{}", path, child.name);
            self.node_matches(&child_path, &child.name, &child.children)
        })
    }

    pub fn render(&self) -> String {
        fn render_node(
            tree: &DirectoryTree,
            node: &DirectoryNode,
            path: &str,
            depth: usize,
            out: &mut Vec<String>,
        ) {
            if !tree.node_matches(path, &node.name, &node.children) {
                return;
            }

            let indent = "  ".repeat(depth);
            let icon = if node.is_dir {
                if tree.expanded.contains(path) {
                    "v"
                } else {
                    ">"
                }
            } else {
                "f"
            };

            let selected = tree.selected_path.as_deref() == Some(path);
            let line = if selected {
                format!("{}\x1b[7m{} {}\x1b[0m", indent, icon, node.name)
            } else {
                format!("{}{} {}", indent, icon, node.name)
            };
            out.push(line);

            if node.is_dir && tree.expanded.contains(path) {
                for child in &node.children {
                    let child_path = format!("{}/{}", path, child.name);
                    render_node(tree, child, &child_path, depth + 1, out);
                }
            }
        }

        let mut out = Vec::new();
        render_node(self, &self.root, &self.root.name, 0, &mut out);
        out.join("\n")
    }
}

impl crate::reconciler::paint::Paint for DirectoryTree {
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
        self.paint_node_to_buffer(
            buffer,
            &self.root,
            &self.root.name,
            x,
            y,
            width,
            clip,
            fg,
            &mut row,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        self.count_visible(&self.root, &self.root.name)
    }
}

impl DirectoryTree {
    fn paint_node_to_buffer(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        node: &DirectoryNode,
        path: &str,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
        fg: i32,
        row: &mut usize,
    ) {
        if !self.node_matches(path, &node.name, &node.children) {
            return;
        }
        let depth = path.matches('/').count();
        let indent = "  ".repeat(depth);
        let icon = if node.is_dir {
            if self.expanded.contains(path) {
                "v"
            } else {
                ">"
            }
        } else {
            "f"
        };
        let line = format!("{}{} {}", indent, icon, node.name);
        let cy = y + *row;
        let node_fg = if self.selected_path.as_deref() == Some(path) {
            crate::core::types::parse_color(Some("cyan".to_string()))
        } else if node.is_dir {
            crate::core::types::parse_color(Some("blue".to_string()))
        } else {
            fg
        };
        let attrs = if self.selected_path.as_deref() == Some(path) {
            crate::core::types::Attr::BOLD | crate::core::types::Attr::INVERSE
        } else {
            crate::core::types::Attr::NONE
        };
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            cy,
            width,
            &line,
            node_fg,
            crate::core::types::DEFAULT_COLOR,
            attrs,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        *row += 1;

        if node.is_dir && self.expanded.contains(path) {
            for child in &node.children {
                let child_path = format!("{}/{}", path, child.name);
                self.paint_node_to_buffer(buffer, child, &child_path, x, y, width, clip, fg, row);
            }
        }
    }

    fn count_visible(&self, node: &DirectoryNode, path: &str) -> usize {
        if !self.node_matches(path, &node.name, &node.children) {
            return 0;
        }
        let mut count = 1;
        if node.is_dir && self.expanded.contains(path) {
            for child in &node.children {
                let child_path = format!("{}/{}", path, child.name);
                count += self.count_visible(child, &child_path);
            }
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_tree() -> DirectoryTree {
        DirectoryTree::new(
            DirectoryNode::dir("src")
                .with_child(DirectoryNode::file("main.rs"))
                .with_child(DirectoryNode::file(".hidden.rs"))
                .with_child(
                    DirectoryNode::dir("components").with_child(DirectoryNode::file("mod.rs")),
                ),
        )
    }

    #[test]
    fn test_directory_tree_expand_and_collapse() {
        let expanded = sample_tree().expand_path("src/components").render();
        assert!(expanded.contains("mod.rs"));

        let collapsed = sample_tree().collapse_path("src").render();
        assert!(!collapsed.contains("main.rs"));
    }

    #[test]
    fn test_directory_tree_selected_path() {
        let out = sample_tree().selected_path("src/main.rs").render();
        assert!(out.contains("\x1b[7m"));
    }

    #[test]
    fn test_directory_tree_hidden_and_filter() {
        let no_hidden = sample_tree().show_hidden(false).render();
        assert!(!no_hidden.contains(".hidden.rs"));

        let filtered = sample_tree().with_filter("component").render();
        assert!(filtered.contains("components"));
        assert!(!filtered.contains("main.rs"));
    }
}
