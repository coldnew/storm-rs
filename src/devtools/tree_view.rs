//! Tree view — serializes the render tree into a readable string.

use crate::reconciler::types::RenderNode;

pub fn serialize_tree(root: &RenderNode, max_depth: Option<usize>) -> String {
    let limit = max_depth.unwrap_or(usize::MAX);
    let mut lines = Vec::new();
    for child in &root.children {
        serialize_node(child, 0, limit, &mut lines);
    }
    lines.join("\n")
}

fn serialize_node(node: &RenderNode, depth: usize, max_depth: usize, lines: &mut Vec<String>) {
    if depth > max_depth {
        return;
    }

    let indent = "  ".repeat(depth);
    let annotations = describe_element(node);
    if annotations.is_empty() {
        lines.push(format!("{}{}", indent, node.tag));
    } else {
        lines.push(format!("{}{} ({})", indent, node.tag, annotations));
    }

    for child in &node.children {
        serialize_node(child, depth + 1, max_depth, lines);
    }
}

fn describe_element(node: &RenderNode) -> String {
    let mut attrs = Vec::new();

    if let Some(dir) = node.props.get("flexDirection") {
        attrs.push(dir.as_str().unwrap_or("row").to_string());
    }

    if let Some(layout) = &node.layout {
        if layout.width > 0.0 || layout.height > 0.0 {
            attrs.push(format!("{}x{}", layout.width, layout.height));
        }
    }

    if node.tag == "tui-text" || node.tag == "Text" {
        let text_content = collect_text(node);
        if !text_content.is_empty() {
            let display = if text_content.len() > 30 {
                format!("{:?}...", &text_content[..27.min(text_content.len())])
            } else {
                format!("{:?}", text_content)
            };
            attrs.insert(0, display);
        }
    }

    if let Some(fg) = node.props.get("color") {
        attrs.push(format!("fg={}", fg));
    }
    if node.props.contains_key("bold") {
        attrs.push("bold".to_string());
    }
    if node.props.contains_key("dim") || node.props.contains_key("dimColor") {
        attrs.push("dim".to_string());
    }
    if node.props.contains_key("italic") {
        attrs.push("italic".to_string());
    }
    if node.props.contains_key("underline") {
        attrs.push("underline".to_string());
    }
    if node.props.contains_key("inverse") {
        attrs.push("inverse".to_string());
    }
    if let Some(border) = node.props.get("borderStyle") {
        if border.as_str() != Some("none") {
            attrs.push(format!("border={}", border));
        }
    }

    attrs.join(", ")
}

fn collect_text(node: &RenderNode) -> String {
    let mut result = String::new();
    for child in &node.children {
        if child.tag == "#text" {
            if let Some(t) = child.props.get("text") {
                result.push_str(t.as_str().unwrap_or(""));
            }
        } else if child.tag == "tui-text" || child.tag == "Text" {
            result.push_str(&collect_text(child));
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reconciler::types::RenderNode;
    use serde_json::Value;

    #[test]
    fn test_serialize_empty_tree() {
        let root = RenderNode::new("root");
        let output = serialize_tree(&root, None);
        assert!(output.is_empty());
    }

    #[test]
    fn test_serialize_simple_tree() {
        let mut root = RenderNode::new("root");
        root.children.push(RenderNode::new("Box"));
        root.children.push(RenderNode::new("Text"));
        let output = serialize_tree(&root, None);
        assert!(output.contains("Box"));
        assert!(output.contains("Text"));
    }

    #[test]
    fn test_serialize_with_depth() {
        let mut root = RenderNode::new("root");
        let mut outer = RenderNode::new("Box");
        let inner = RenderNode::new("Text");
        outer.children.push(inner);
        root.children.push(outer);
        let output = serialize_tree(&root, None);
        assert!(output.contains("  Text"));
    }

    #[test]
    fn test_serialize_with_max_depth() {
        let mut root = RenderNode::new("root");
        let mut outer = RenderNode::new("Box");
        let inner = RenderNode::new("Text");
        outer.children.push(inner);
        root.children.push(outer);
        let output = serialize_tree(&root, Some(0));
        assert!(!output.contains("Text"));
    }

    #[test]
    fn test_describe_element_with_props() {
        let mut root = RenderNode::new("root");
        let mut node = RenderNode::new("Box");
        node.props.insert(
            "flexDirection".to_string(),
            Value::String("column".to_string()),
        );
        node.props.insert("bold".to_string(), Value::Bool(true));
        root.children.push(node);
        let output = serialize_tree(&root, None);
        assert!(output.contains("column"));
        assert!(output.contains("bold"));
    }
}
