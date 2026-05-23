//! RsxNode - the core tree structure for RSX declarative component trees.

use std::collections::HashMap;

/// Trait for values that can be converted into an RsxNode child.
/// Implemented for RsxNode itself and all Display types.
pub trait IntoRsxChild {
    fn into_child(self) -> RsxNode;
}

impl IntoRsxChild for RsxNode {
    fn into_child(self) -> RsxNode {
        self
    }
}

impl IntoRsxChild for &str {
    fn into_child(self) -> RsxNode {
        RsxNode::text(self)
    }
}

impl IntoRsxChild for String {
    fn into_child(self) -> RsxNode {
        RsxNode::text(&self)
    }
}

impl IntoRsxChild for std::fmt::Arguments<'_> {
    fn into_child(self) -> RsxNode {
        RsxNode::text(&self.to_string())
    }
}

macro_rules! impl_into_rsx_child_display {
    ($($ty:ty),*) => {
        $(
            impl IntoRsxChild for $ty {
                fn into_child(self) -> RsxNode {
                    RsxNode::text(&self.to_string())
                }
            }
        )*
    };
}

impl_into_rsx_child_display!(u8, u16, u32, u64, usize, i8, i16, i32, i64, f32, f64, bool);

/// A node in the RSX component tree.
///
/// Represents a declarative component with tag name, props, children,
/// and optional text content. This is the fundamental building block
/// produced by the `rsx!` macro.
#[derive(Debug, Clone)]
pub struct RsxNode {
    /// Component tag name (e.g., "box", "text", "button").
    pub tag: String,
    /// Key-value properties for the component.
    pub props: HashMap<String, String>,
    /// Child nodes.
    pub children: Vec<RsxNode>,
    /// Text content (for leaf text nodes).
    pub text: Option<String>,
}

impl RsxNode {
    /// Create a new RsxNode with the given tag name.
    pub fn new(tag: &str) -> Self {
        Self {
            tag: tag.to_string(),
            props: HashMap::new(),
            children: Vec::new(),
            text: None,
        }
    }

    /// Create a text node.
    pub fn text(content: &str) -> Self {
        Self {
            tag: "__text".to_string(),
            props: HashMap::new(),
            children: Vec::new(),
            text: Some(content.to_string()),
        }
    }

    /// Set a string property.
    pub fn set_prop(mut self, key: &str, value: impl Into<String>) -> Self {
        self.props.insert(key.to_string(), value.into());
        self
    }

    /// Set a property from any Display value.
    pub fn set_prop_value<T: std::fmt::Display>(mut self, key: &str, value: T) -> Self {
        self.props.insert(key.to_string(), value.to_string());
        self
    }

    /// Add a child node.
    pub fn add_child(mut self, child: RsxNode) -> Self {
        self.children.push(child);
        self
    }

    /// Add a child from an expression that may be either an RsxNode or Display value.
    /// If the expression is an RsxNode, adds it as a child directly.
    /// Otherwise, converts to text.
    pub fn add_child_expr<T: IntoRsxChild>(mut self, child: T) -> Self {
        self.children.push(child.into_child());
        self
    }

    /// Create an RsxNode from an expression — if it's already an RsxNode, returns it;
    /// otherwise wraps in a text node.
    pub fn from_expr<T: IntoRsxChild>(expr: T) -> Self {
        expr.into_child()
    }

    /// Set text content.
    pub fn with_text(mut self, text: &str) -> Self {
        self.text = Some(text.to_string());
        self
    }

    /// Check if a boolean prop is set (present and "true" or just present).
    pub fn has_prop(&self, key: &str) -> bool {
        match self.props.get(key) {
            Some(v) => v == "true" || v.is_empty(),
            None => false,
        }
    }

    /// Get a prop value.
    pub fn get_prop(&self, key: &str) -> Option<&str> {
        self.props.get(key).map(|s| s.as_str())
    }

    /// Get a prop value parsed as a type.
    pub fn get_prop_parsed<T: std::str::FromStr>(&self, key: &str) -> Option<T> {
        self.props.get(key).and_then(|v| v.parse().ok())
    }

    /// Render this node tree to a string.
    pub fn render(&self) -> String {
        crate::rsx::render::render_node(self)
    }

    pub fn to_render_node(&self) -> crate::reconciler::types::RenderNode {
        use crate::reconciler::types::RenderNode as RN;

        let tag = self.tag.as_str();
        let mut node = RN::new(tag);

        if let Some(ref text) = self.text {
            node.props
                .insert("text".to_string(), serde_json::json!(text));
            let mut text_node = RN::new("#text");
            text_node
                .props
                .insert("text".to_string(), serde_json::json!(text));
            node.children.push(text_node);
        }

        for (key, value) in &self.props {
            let json_val = if value == "true" {
                serde_json::json!(true)
            } else if value == "false" {
                serde_json::json!(false)
            } else if let Ok(n) = value.parse::<i64>() {
                serde_json::json!(n)
            } else if let Ok(f) = value.parse::<f64>() {
                serde_json::json!(f)
            } else {
                serde_json::json!(value)
            };
            node.props.insert(key.clone(), json_val);
        }

        for child in &self.children {
            node.children.push(child.to_render_node());
        }

        node
    }
}

impl Default for RsxNode {
    fn default() -> Self {
        Self::new("box")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rsx_node_construction() {
        let node = RsxNode::new("box")
            .set_prop("title", "Panel")
            .set_prop_value("flex_grow", 1)
            .add_child(RsxNode::text("Hello"))
            .add_child(RsxNode::new("spacer"));

        assert_eq!(node.tag, "box");
        assert_eq!(node.get_prop("title"), Some("Panel"));
        assert_eq!(node.get_prop_parsed::<i32>("flex_grow"), Some(1));
        assert_eq!(node.children.len(), 2);
    }

    #[test]
    fn test_has_prop() {
        let node = RsxNode::new("text").set_prop("bold", "true");
        assert!(node.has_prop("bold"));
        assert!(!node.has_prop("italic"));
    }

    #[test]
    fn test_text_node() {
        let node = RsxNode::text("Hello, World!");
        assert_eq!(node.text, Some("Hello, World!".to_string()));
        assert_eq!(node.tag, "__text");
    }

    #[test]
    fn test_to_render_node_props() {
        let node = RsxNode::new("text")
            .set_prop("bold", "true")
            .set_prop("color", "cyan")
            .set_prop_value("width", 40);
        let rn = node.to_render_node();
        assert_eq!(rn.tag, "text");
        assert_eq!(rn.props.get("bold").unwrap().as_bool(), Some(true));
        assert_eq!(rn.props.get("width").unwrap().as_i64(), Some(40));
        assert_eq!(rn.props.get("color").unwrap().as_str(), Some("cyan"));
    }

    #[test]
    fn test_to_render_node_text() {
        let node = RsxNode::text("Hello");
        let rn = node.to_render_node();
        assert_eq!(rn.tag, "__text");
        assert!(rn.props.contains_key("text"));
        assert!(!rn.children.is_empty());
        assert_eq!(rn.children[0].tag, "#text");
    }

    #[test]
    fn test_render_rsx_output() {
        let tree = RsxNode::new("box")
            .set_prop("borderStyle", "round")
            .set_prop("borderColor", "cyan")
            .add_child(
                RsxNode::new("text")
                    .set_prop("bold", "true")
                    .add_child(RsxNode::text("Hello, Storm!")),
            );
        let output = crate::rsx::render_rsx(&tree, 40, 5);
        assert!(
            !output.is_empty(),
            "render_rsx should produce non-empty output"
        );
    }

    #[test]
    fn test_render_rsx_simple_text() {
        let tree = RsxNode::new("text")
            .set_prop("bold", "true")
            .add_child(RsxNode::text("Simple text"));
        let output = crate::rsx::render_rsx(&tree, 40, 5);
        assert!(
            !output.is_empty(),
            "render_rsx should produce non-empty output for simple text"
        );
    }
}
