//! Reconciler types for the render pipeline.

use crate::layout::LayoutResult;

/// Render node in the tree.
#[derive(Debug, Clone)]
pub struct RenderNode {
    pub id: u64,
    pub tag: String,
    pub props: std::collections::HashMap<String, serde_json::Value>,
    pub children: Vec<RenderNode>,
    pub layout: Option<LayoutResult>,
    pub is_static: bool,
}

impl RenderNode {
    pub fn new(tag: &str) -> Self {
        Self {
            id: 0,
            tag: tag.to_string(),
            props: std::collections::HashMap::new(),
            children: Vec::new(),
            layout: None,
            is_static: false,
        }
    }

    pub fn with_id(mut self, id: u64) -> Self {
        self.id = id;
        self
    }

    pub fn with_children(mut self, children: Vec<RenderNode>) -> Self {
        self.children = children;
        self
    }

    pub fn with_prop(mut self, key: &str, value: serde_json::Value) -> Self {
        self.props.insert(key.to_string(), value);
        self
    }

    pub fn with_layout(mut self, layout: LayoutResult) -> Self {
        self.layout = Some(layout);
        self
    }

    pub fn static_flag(mut self, is_static: bool) -> Self {
        self.is_static = is_static;
        self
    }
}

/// Render tree root.
#[derive(Debug, Clone)]
pub struct RenderTree {
    pub root: RenderNode,
    pub width: usize,
    pub height: usize,
}

impl RenderTree {
    pub fn new(root: RenderNode, width: usize, height: usize) -> Self {
        Self {
            root,
            width,
            height,
        }
    }
}

/// Frame output for rendering.
#[derive(Debug, Clone)]
pub struct FrameOutput {
    pub ansi_output: String,
    pub frame_number: u64,
    pub render_time_ms: f64,
    pub changed_cells: usize,
    pub total_cells: usize,
}

/// Render options.
#[derive(Debug, Clone)]
pub struct RenderOptions {
    pub width: usize,
    pub height: usize,
    pub fps: u32,
    pub patch_console: bool,
    pub debug: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            width: 80,
            height: 24,
            fps: 60,
            patch_console: false,
            debug: false,
        }
    }
}
