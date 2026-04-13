//! Render pipeline that processes render trees and produces ANSI output.

use crate::core::buffer::ScreenBuffer;
use crate::core::diff::DiffRenderer;
use crate::core::render_context::RenderContext;
use crate::layout::compute_layout;
use crate::reconciler::tree_renderer::paint_tree;
use crate::reconciler::types::{FrameOutput, RenderNode, RenderTree};
use std::time::Instant;

pub struct RenderPipeline {
    screen_buffer: ScreenBuffer,
    diff_renderer: DiffRenderer,
    render_context: RenderContext,
    _node_id_counter: u64,
}

impl RenderPipeline {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            screen_buffer: ScreenBuffer::new(width, height),
            diff_renderer: DiffRenderer::new(width, height),
            render_context: RenderContext::new(width, height),
            _node_id_counter: 0,
        }
    }

    pub fn render(&mut self, tree: &RenderTree) -> FrameOutput {
        let start = Instant::now();

        let root_bg = tree
            .root
            .props
            .get("backgroundColor")
            .and_then(|v| v.as_str());

        let paint_result = paint_tree(&tree.root, tree.width, tree.height, root_bg);

        self.screen_buffer = paint_result.buffer;

        self.render_context.advance_frame();

        let diff_result =
            self.diff_renderer
                .render(&self.screen_buffer, &[], Some(&self.render_context));

        let render_time_ms = start.elapsed().as_secs_f64() * 1000.0;

        FrameOutput {
            ansi_output: diff_result.output,
            frame_number: self.render_context.frame_count,
            render_time_ms,
            changed_cells: diff_result.changed_lines,
            total_cells: tree.width * tree.height,
        }
    }

    pub fn render_with_layout(&mut self, tree: &RenderTree) -> FrameOutput {
        let start = Instant::now();

        let mut root_with_layout = tree.root.clone();
        let layout = compute_layout(
            &render_node_to_layout(&root_with_layout),
            tree.width as f32,
            tree.height as f32,
        );
        apply_layout_to_node(&mut root_with_layout, &layout);

        let root_bg = root_with_layout
            .props
            .get("backgroundColor")
            .and_then(|v| v.as_str());

        let paint_result = paint_tree(&root_with_layout, tree.width, tree.height, root_bg);

        self.screen_buffer = paint_result.buffer;

        self.render_context.advance_frame();

        let diff_result =
            self.diff_renderer
                .render(&self.screen_buffer, &[], Some(&self.render_context));

        let render_time_ms = start.elapsed().as_secs_f64() * 1000.0;

        FrameOutput {
            ansi_output: diff_result.output,
            frame_number: self.render_context.frame_count,
            render_time_ms,
            changed_cells: diff_result.changed_lines,
            total_cells: tree.width * tree.height,
        }
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        self.screen_buffer.resize(width, height);
        self.diff_renderer.resize(width, height);
        self.render_context.resize(width, height);
    }

    pub fn frame_count(&self) -> u64 {
        self.render_context.frame_count
    }

    pub fn invalidate_layout(&mut self) {
        self.render_context.invalidate_layout();
    }

    pub fn buffer(&self) -> &ScreenBuffer {
        &self.screen_buffer
    }

    pub fn buffer_mut(&mut self) -> &mut ScreenBuffer {
        &mut self.screen_buffer
    }
}

fn apply_layout_to_node(node: &mut RenderNode, layout: &crate::layout::LayoutResult) {
    node.layout = Some(layout.clone());
    for (i, child) in node.children.iter_mut().enumerate() {
        if i < layout.children.len() {
            apply_layout_to_node(child, &layout.children[i]);
        }
    }
}

/// Convert a RenderNode to a LayoutNode.
pub fn render_node_to_layout(node: &RenderNode) -> crate::layout::LayoutNode {
    let mut props = crate::layout::LayoutProps::default();

    if let Some(width) = node.props.get("width").and_then(|v| v.as_f64()) {
        props.width = Some(width as f32);
    }
    if let Some(height) = node.props.get("height").and_then(|v| v.as_f64()) {
        props.height = Some(height as f32);
    }
    if let Some(flex_grow) = node.props.get("flexGrow").and_then(|v| v.as_f64()) {
        props.flex_grow = flex_grow as f32;
    }

    let children: Vec<_> = node.children.iter().map(render_node_to_layout).collect();

    crate::layout::LayoutNode::new(props).with_children(children)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pipeline_creation() {
        let pipeline = RenderPipeline::new(80, 24);
        assert_eq!(pipeline.frame_count(), 0);
    }

    #[test]
    fn test_pipeline_render() {
        let mut pipeline = RenderPipeline::new(80, 24);

        let tree = RenderTree::new(
            RenderNode::new("root")
                .with_prop("width", serde_json::json!(80.0))
                .with_prop("height", serde_json::json!(24.0)),
            80,
            24,
        );

        let output = pipeline.render(&tree);
        assert!(output.frame_number > 0);
        assert!(output.render_time_ms >= 0.0);
    }

    #[test]
    fn test_pipeline_render_with_layout() {
        let mut pipeline = RenderPipeline::new(80, 24);

        let mut child = RenderNode::new("box");
        child
            .props
            .insert("borderStyle".to_string(), serde_json::json!("round"));
        child
            .props
            .insert("width".to_string(), serde_json::json!(40.0));
        child
            .props
            .insert("height".to_string(), serde_json::json!(10.0));

        let root = RenderNode::new("root").with_children(vec![child]);
        let tree = RenderTree::new(root, 80, 24);

        let output = pipeline.render_with_layout(&tree);
        assert!(output.frame_number > 0);
    }

    #[test]
    fn test_pipeline_resize() {
        let mut pipeline = RenderPipeline::new(80, 24);
        pipeline.resize(120, 40);
        assert_eq!(pipeline.buffer().width, 120);
        assert_eq!(pipeline.buffer().height, 40);
    }
}
