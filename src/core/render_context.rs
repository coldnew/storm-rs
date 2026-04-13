//! Render context for frame-level rendering state.

use crate::core::buffer::ScreenBuffer;
use crate::core::diff::{LinkRange, ScrollViewFrame};
use std::collections::HashMap;

/// Image region that should be handled specially during rendering.
#[derive(Debug, Clone)]
pub struct ImageRegion {
    pub x1: usize,
    pub y1: usize,
    pub x2: usize,
    pub y2: usize,
    pub protocol: String,
}

/// Render context passed to the diff renderer each frame.
#[derive(Debug)]
pub struct RenderContext {
    pub layout_invalidated: bool,
    pub prev_scroll_view_states: HashMap<String, ScrollViewFrame>,
    pub scroll_view_states: HashMap<String, ScrollViewFrame>,
    pub image_regions: HashMap<usize, Vec<(usize, usize)>>,
    pub frame_count: u64,
    pub is_first_frame: bool,
    pub width: usize,
    pub height: usize,
    pub cursor_x: i32,
    pub cursor_y: i32,
    pub links: Vec<LinkRange>,
    pub root_background: Option<String>,
    pub _buffer: Option<Box<ScreenBuffer>>,
}

impl RenderContext {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            layout_invalidated: false,
            prev_scroll_view_states: HashMap::new(),
            scroll_view_states: HashMap::new(),
            image_regions: HashMap::new(),
            frame_count: 0,
            is_first_frame: true,
            width,
            height,
            cursor_x: -1,
            cursor_y: -1,
            links: Vec::new(),
            root_background: None,
            _buffer: None,
        }
    }

    pub fn buffer_width(&self) -> usize {
        self._buffer.as_ref().map(|b| b.width).unwrap_or(0)
    }
    pub fn buffer_height(&self) -> usize {
        self._buffer.as_ref().map(|b| b.height).unwrap_or(0)
    }
    pub fn take_buffer(&mut self) -> Option<ScreenBuffer> {
        self._buffer.take().map(|b| *b)
    }

    pub fn register_scroll_view(&mut self, id: String, frame: ScrollViewFrame) {
        self.scroll_view_states.insert(id, frame);
    }

    pub fn register_image_region(&mut self, region: ImageRegion) {
        for y in region.y1..=region.y2 {
            self.image_regions
                .entry(y)
                .or_default()
                .push((region.x1, region.x2));
        }
    }

    pub fn advance_frame(&mut self) {
        self.prev_scroll_view_states = self.scroll_view_states.clone();
        self.scroll_view_states.clear();
        self.image_regions.clear();
        self.frame_count += 1;
        self.is_first_frame = false;
    }

    pub fn invalidate_layout(&mut self) {
        self.layout_invalidated = true;
    }

    pub fn reset_layout_invalidated(&mut self) {
        self.layout_invalidated = false;
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        self.invalidate_layout();
    }
}

/// Render metrics collected during a frame.
#[derive(Debug, Default)]
pub struct RenderMetrics {
    pub frame_time_us: u64,
    pub cells_rendered: usize,
    pub cells_changed: usize,
    pub ansi_bytes: usize,
    pub scroll_views: usize,
    pub image_regions: usize,
}

impl RenderMetrics {
    pub fn new() -> Self {
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_context_lifecycle() {
        let mut ctx = RenderContext::new(80, 24);
        assert!(ctx.is_first_frame);
        assert_eq!(ctx.frame_count, 0);

        ctx.advance_frame();
        assert!(!ctx.is_first_frame);
        assert_eq!(ctx.frame_count, 1);
    }

    #[test]
    fn test_scroll_view_registration() {
        let mut ctx = RenderContext::new(80, 24);
        ctx.register_scroll_view(
            "main".to_string(),
            ScrollViewFrame {
                scroll_top: 0,
                screen_x1: 0,
                screen_x2: 80,
                screen_y1: 0,
                screen_y2: 23,
            },
        );
        assert!(ctx.scroll_view_states.contains_key("main"));

        ctx.advance_frame();
        assert!(ctx.prev_scroll_view_states.contains_key("main"));
        assert!(!ctx.scroll_view_states.contains_key("main"));
    }

    #[test]
    fn test_layout_invalidation() {
        let mut ctx = RenderContext::new(80, 24);
        assert!(!ctx.layout_invalidated);

        ctx.invalidate_layout();
        assert!(ctx.layout_invalidated);

        ctx.reset_layout_invalidated();
        assert!(!ctx.layout_invalidated);
    }
}
