//! RSX module - declarative DSL for building component trees.
//!
//! Provides two macro syntaxes:
//!
//! - `rsx!` — Rust-idiomatic function-call syntax: `Box(title = "Panel") { Text(bold) { "Hi" } }`
//! - `jsx!` — Real JSX syntax with angle brackets: `<Box title="Panel"><Text bold>"Hi"</Text></Box>`
//!
//! # JSX Example
//!
//! ```rust,ignore
//! use storm_rs::jsx;
//!
//! let tree = jsx! {
//!     <Box title="Panel" border>
//!         <Text bold>"Hello, Storm!"</Text>
//!         <Spacer />
//!         <Button focused>"Click me"</Button>
//!     </Box>
//! };
//!
//! let _rendered = tree.render();
//! ```

pub mod macros;
pub mod node;
pub mod render;

pub use node::RsxNode;

pub use storm_rs_macros::jsx;

use crate::core::diff::DiffRenderer;
use crate::core::render_context::RenderContext;
use crate::layout::compute_layout;
use crate::reconciler::tree_renderer::paint_tree;
use crate::reconciler::types::RenderTree;

pub fn render_rsx(node: &RsxNode, width: usize, height: usize) -> String {
    let render_node = node.to_render_node();

    let mut layout_node = crate::reconciler::render_pipeline::render_node_to_layout(&render_node);
    set_measure_text(&render_node, &mut layout_node);

    let layout = compute_layout(&layout_node, width as f32, height as f32);

    fn apply_layout(n: &mut crate::reconciler::types::RenderNode, l: &crate::layout::LayoutResult) {
        n.layout = Some(l.clone());
        for (i, c) in n.children.iter_mut().enumerate() {
            if i < l.children.len() {
                apply_layout(c, &l.children[i]);
            }
        }
    }

    let mut render_node = render_node;
    apply_layout(&mut render_node, &layout);

    let tree = RenderTree::new(render_node, width, height);
    let paint_result = paint_tree(&tree.root, width, height, None);

    let mut diff = DiffRenderer::new(width, height);
    let mut ctx = RenderContext::new(width, height);
    let result = diff.render(&paint_result.buffer, &[], Some(&ctx));
    result.output
}

fn set_measure_text(
    node: &crate::reconciler::types::RenderNode,
    layout: &mut crate::layout::LayoutNode,
) {
    if node.tag == "text" || node.tag == "#text" || node.tag == "__text" {
        let text = node
            .props
            .get("text")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let text_width = crate::core::unicode::string_width(text) as f32;
        layout.natural_width = Some(text_width);
        layout.natural_height = Some(1.0);
    }

    let children = layout.children_mut();
    for (i, child) in children.iter_mut().enumerate() {
        if i < node.children.len() {
            set_measure_text(&node.children[i], child);
        }
    }
}
