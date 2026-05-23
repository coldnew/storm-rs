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
    use crate::layout::{
        Align, AlignSelf, Display, FlexDirection, FlexWrap, Justify, Overflow, Position,
    };

    let mut props = crate::layout::LayoutProps::default();

    if let Some(v) = node.props.get("display").and_then(|v| v.as_str()) {
        props.display = match v {
            "none" => Display::None,
            "grid" => Display::Grid,
            _ => Display::Flex,
        };
    }
    if let Some(v) = node.props.get("flexDirection").and_then(|v| v.as_str()) {
        props.flex_direction = match v {
            "row" => FlexDirection::Row,
            "row-reverse" => FlexDirection::RowReverse,
            "column-reverse" => FlexDirection::ColumnReverse,
            _ => FlexDirection::Column,
        };
    }
    if let Some(v) = node.props.get("flexWrap").and_then(|v| v.as_str()) {
        props.flex_wrap = match v {
            "wrap" => FlexWrap::Wrap,
            "wrap-reverse" => FlexWrap::WrapReverse,
            _ => FlexWrap::NoWrap,
        };
    }
    if let Some(v) = node
        .props
        .get("flexGrow")
        .or_else(|| node.props.get("flex"))
        .and_then(|v| v.as_f64())
    {
        props.flex_grow = v as f32;
    }
    if let Some(v) = node.props.get("flexShrink").and_then(|v| v.as_f64()) {
        props.flex_shrink = v as f32;
    }
    if let Some(v) = node.props.get("flexBasis").and_then(|v| v.as_f64()) {
        props.flex_basis = Some(v as f32);
    }
    if let Some(v) = node.props.get("justifyContent").and_then(|v| v.as_str()) {
        props.justify_content = match v {
            "flex-end" => Justify::FlexEnd,
            "center" => Justify::Center,
            "space-between" => Justify::SpaceBetween,
            "space-around" => Justify::SpaceAround,
            "space-evenly" => Justify::SpaceEvenly,
            _ => Justify::FlexStart,
        };
    }
    if let Some(v) = node.props.get("alignItems").and_then(|v| v.as_str()) {
        props.align_items = match v {
            "flex-start" => Align::FlexStart,
            "flex-end" => Align::FlexEnd,
            "center" => Align::Center,
            "baseline" => Align::Baseline,
            _ => Align::Stretch,
        };
    }
    if let Some(v) = node.props.get("alignSelf").and_then(|v| v.as_str()) {
        props.align_self = match v {
            "flex-start" => AlignSelf::FlexStart,
            "flex-end" => AlignSelf::FlexEnd,
            "center" => AlignSelf::Center,
            "stretch" => AlignSelf::Stretch,
            "baseline" => AlignSelf::Baseline,
            _ => AlignSelf::Auto,
        };
    }
    if let Some(v) = node.props.get("alignContent").and_then(|v| v.as_str()) {
        props.align_content = match v {
            "flex-start" => Align::FlexStart,
            "flex-end" => Align::FlexEnd,
            "center" => Align::Center,
            "baseline" => Align::Baseline,
            _ => Align::Stretch,
        };
    }
    if let Some(v) = node.props.get("width").and_then(|v| v.as_f64()) {
        props.width = Some(v as f32);
    }
    if let Some(v) = node.props.get("height").and_then(|v| v.as_f64()) {
        props.height = Some(v as f32);
    }
    if let Some(v) = node.props.get("minWidth").and_then(|v| v.as_f64()) {
        props.min_width = Some(v as f32);
    }
    if let Some(v) = node.props.get("minHeight").and_then(|v| v.as_f64()) {
        props.min_height = Some(v as f32);
    }
    if let Some(v) = node.props.get("maxWidth").and_then(|v| v.as_f64()) {
        props.max_width = Some(v as f32);
    }
    if let Some(v) = node.props.get("maxHeight").and_then(|v| v.as_f64()) {
        props.max_height = Some(v as f32);
    }

    // Padding: support both CSS (padding/paddingX/paddingY/per-side) styles
    if let Some(v) = node.props.get("padding").and_then(|v| v.as_f64()) {
        let p = v as f32;
        props.padding_top = p;
        props.padding_right = p;
        props.padding_bottom = p;
        props.padding_left = p;
    }
    if let Some(v) = node.props.get("paddingX").and_then(|v| v.as_f64()) {
        let p = v as f32;
        props.padding_left = p;
        props.padding_right = p;
    }
    if let Some(v) = node.props.get("paddingY").and_then(|v| v.as_f64()) {
        let p = v as f32;
        props.padding_top = p;
        props.padding_bottom = p;
    }
    if let Some(v) = node.props.get("paddingTop").and_then(|v| v.as_f64()) {
        props.padding_top = v as f32;
    }
    if let Some(v) = node.props.get("paddingRight").and_then(|v| v.as_f64()) {
        props.padding_right = v as f32;
    }
    if let Some(v) = node.props.get("paddingBottom").and_then(|v| v.as_f64()) {
        props.padding_bottom = v as f32;
    }
    if let Some(v) = node.props.get("paddingLeft").and_then(|v| v.as_f64()) {
        props.padding_left = v as f32;
    }

    // Margin
    if let Some(v) = node.props.get("margin").and_then(|v| v.as_f64()) {
        let m = v as f32;
        props.margin_top = m;
        props.margin_right = m;
        props.margin_bottom = m;
        props.margin_left = m;
    }
    if let Some(v) = node.props.get("marginX").and_then(|v| v.as_f64()) {
        let m = v as f32;
        props.margin_left = m;
        props.margin_right = m;
    }
    if let Some(v) = node.props.get("marginY").and_then(|v| v.as_f64()) {
        let m = v as f32;
        props.margin_top = m;
        props.margin_bottom = m;
    }
    if let Some(v) = node.props.get("marginTop").and_then(|v| v.as_f64()) {
        props.margin_top = v as f32;
    }
    if let Some(v) = node.props.get("marginRight").and_then(|v| v.as_f64()) {
        props.margin_right = v as f32;
    }
    if let Some(v) = node.props.get("marginBottom").and_then(|v| v.as_f64()) {
        props.margin_bottom = v as f32;
    }
    if let Some(v) = node.props.get("marginLeft").and_then(|v| v.as_f64()) {
        props.margin_left = v as f32;
    }

    // Gap
    if let Some(v) = node.props.get("gap").and_then(|v| v.as_f64()) {
        let g = v as f32;
        props.gap = g;
        props.row_gap = g;
        props.column_gap = g;
    }
    if let Some(v) = node.props.get("rowGap").and_then(|v| v.as_f64()) {
        props.row_gap = v as f32;
    }
    if let Some(v) = node.props.get("columnGap").and_then(|v| v.as_f64()) {
        props.column_gap = v as f32;
    }

    // Overflow
    if let Some(v) = node.props.get("overflow").and_then(|v| v.as_str()) {
        let o = match v {
            "hidden" => Overflow::Hidden,
            "scroll" => Overflow::Scroll,
            _ => Overflow::Visible,
        };
        props.overflow_x = o;
        props.overflow_y = o;
    }
    if let Some(v) = node.props.get("overflowX").and_then(|v| v.as_str()) {
        props.overflow_x = match v {
            "hidden" => Overflow::Hidden,
            "scroll" => Overflow::Scroll,
            _ => Overflow::Visible,
        };
    }
    if let Some(v) = node.props.get("overflowY").and_then(|v| v.as_str()) {
        props.overflow_y = match v {
            "hidden" => Overflow::Hidden,
            "scroll" => Overflow::Scroll,
            _ => Overflow::Visible,
        };
    }

    // Position
    if let Some(v) = node.props.get("position").and_then(|v| v.as_str()) {
        props.position = match v {
            "relative" => Position::Relative,
            "absolute" => Position::Absolute,
            _ => Position::Static,
        };
    }
    if let Some(v) = node.props.get("top").and_then(|v| v.as_f64()) {
        props.top = Some(v as f32);
    }
    if let Some(v) = node.props.get("right").and_then(|v| v.as_f64()) {
        props.right = Some(v as f32);
    }
    if let Some(v) = node.props.get("bottom").and_then(|v| v.as_f64()) {
        props.bottom = Some(v as f32);
    }
    if let Some(v) = node.props.get("left").and_then(|v| v.as_f64()) {
        props.left = Some(v as f32);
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
