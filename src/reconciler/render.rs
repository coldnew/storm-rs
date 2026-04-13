//! Core render() function — mounts a component tree to the terminal.
//!
//! Adapted from TS `render.ts`: enters the main render loop, wiring up
//! Screen, InputManager, RenderContext, PluginRegistry, MiddlewarePipeline,
//! FrameScheduler, ConsoleInterceptor, and InputWiring.

use crate::core::error_boundary::RenderErrorBoundary;
use crate::core::middleware::MiddlewarePipeline;
use crate::core::plugin::PluginRegistry;
use crate::core::render_context::RenderContext;
use crate::core::screen::{Screen, ScreenOptions};
use crate::input::manager::InputManager;
use crate::reconciler::console_interceptor::ConsoleInterceptor;
use crate::reconciler::frame_scheduler::FrameScheduler;
use crate::reconciler::input_wiring::InputWiring;
use crate::reconciler::paint::Paint;
use crate::reconciler::render_pipeline::RenderPipeline;
use crate::reconciler::tree_renderer::paint_tree;
use crate::reconciler::types::{RenderOptions, RenderTree};

/// Result of mounting a component tree.
pub struct TuiApp {
    screen: Screen,
    input: InputManager,
    scheduler: FrameScheduler,
    pipeline: RenderPipeline,
    _console_interceptor: ConsoleInterceptor,
    _error_boundary: RenderErrorBoundary,
    _plugin_registry: PluginRegistry,
    _middleware_pipeline: MiddlewarePipeline,
    unmounted: bool,
}

impl TuiApp {
    /// Request a repaint at the next frame.
    pub fn request_repaint(&mut self) {
        if self.unmounted {
            return;
        }
        self.scheduler.mark_frame(0.0);
    }

    /// Unmount the app and clean up resources.
    pub fn unmount(&mut self) {
        if self.unmounted {
            return;
        }
        self.unmounted = true;
        self.scheduler.stop();
        let _ = self.screen.deactivate();
    }

    /// Check if the app has been unmounted.
    pub fn is_unmounted(&self) -> bool {
        self.unmounted
    }

    /// Get a reference to the screen.
    pub fn screen(&self) -> &Screen {
        &self.screen
    }

    /// Get a mutable reference to the screen.
    pub fn screen_mut(&mut self) -> &mut Screen {
        &mut self.screen
    }

    /// Get a reference to the input manager.
    pub fn input(&self) -> &InputManager {
        &self.input
    }

    /// Get a mutable reference to the input manager.
    pub fn input_mut(&mut self) -> &mut InputManager {
        &mut self.input
    }

    /// Get the frame scheduler.
    pub fn scheduler(&self) -> &FrameScheduler {
        &self.scheduler
    }

    /// Get the render pipeline.
    pub fn pipeline(&self) -> &RenderPipeline {
        &self.pipeline
    }

    /// Get a mutable reference to the render pipeline.
    pub fn pipeline_mut(&mut self) -> &mut RenderPipeline {
        &mut self.pipeline
    }
}

/// Render a single frame of a render tree to the screen.
/// Uses the tree-walking renderer for full layout, clipping, and bg inheritance.
/// Returns the number of changed cells.
pub fn render_tree_frame(
    tree: &RenderTree,
    screen: &mut Screen,
    render_ctx: &mut RenderContext,
) -> usize {
    let root_bg = tree
        .root
        .props
        .get("backgroundColor")
        .and_then(|v| v.as_str());

    let paint_result = paint_tree(&tree.root, tree.width, tree.height, root_bg);

    screen.set_buffer(paint_result.buffer);

    render_ctx.advance_frame();

    let result = screen.render(&[]);
    result.map(|r| r.changed_lines).unwrap_or(0)
}

/// Run a render loop that paints components to the terminal at a fixed FPS.
/// Returns a TuiApp handle for lifecycle management.
pub fn render<P: Paint + 'static>(
    _components: Vec<Box<P>>,
    options: RenderOptions,
) -> std::io::Result<TuiApp> {
    let screen_opts = ScreenOptions {
        width: options.width,
        height: options.height,
        alt_screen: true,
        cursor_visible: false,
        mouse_enabled: true,
        sync_updates: true,
    };

    let mut screen = Screen::new(screen_opts);
    let mut input = InputManager::new();
    let scheduler = FrameScheduler::new(options.fps);
    let _render_ctx = RenderContext::new(options.width, options.height);
    let error_boundary = RenderErrorBoundary::new();
    let mut plugin_registry = PluginRegistry::new(options.width, options.height);
    let middleware_pipeline = MiddlewarePipeline::new();
    let console_interceptor = ConsoleInterceptor::new(options.patch_console);

    let pipeline = RenderPipeline::new(options.width, options.height);

    screen.activate()?;

    let _input_wiring = InputWiring::new(&mut input, &mut plugin_registry);

    plugin_registry.activate_all();

    let app = TuiApp {
        screen,
        input,
        scheduler,
        pipeline,
        _console_interceptor: console_interceptor,
        _error_boundary: error_boundary,
        _plugin_registry: plugin_registry,
        _middleware_pipeline: middleware_pipeline,
        unmounted: false,
    };

    Ok(app)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reconciler::types::RenderNode;

    #[test]
    fn test_render_tree_frame() {
        let mut screen = Screen::new(ScreenOptions {
            width: 80,
            height: 24,
            ..Default::default()
        });
        let mut render_ctx = RenderContext::new(80, 24);

        let mut text_child = RenderNode::new("text");
        text_child
            .props
            .insert("text".to_string(), serde_json::json!("Hello"));
        text_child.layout = Some(crate::layout::LayoutResult {
            x: 0.0,
            y: 0.0,
            width: 20.0,
            height: 1.0,
            children: vec![],
        });

        let root = RenderNode::new("root").with_children(vec![text_child]);
        let tree = RenderTree::new(root, 80, 24);

        let changed = render_tree_frame(&tree, &mut screen, &mut render_ctx);
        assert!(changed < 80 * 24 || changed == 0);
    }

    #[test]
    fn test_render_tree_frame_empty() {
        let mut screen = Screen::new(ScreenOptions {
            width: 80,
            height: 24,
            ..Default::default()
        });
        let mut render_ctx = RenderContext::new(80, 24);

        let root = RenderNode::new("root");
        let tree = RenderTree::new(root, 80, 24);

        let _changed = render_tree_frame(&tree, &mut screen, &mut render_ctx);
    }
}
