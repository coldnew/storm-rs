//! Extended render types matching storm's render-types.ts.

pub use super::types::{FrameOutput, RenderNode, RenderOptions, RenderTree};

#[derive(Debug, Clone)]
pub struct FullRenderMetrics {
    pub render_time_ms: f64,
    pub line_count: usize,
    pub changed_cells: usize,
    pub total_cells: usize,
}

#[derive(Debug, Clone)]
pub struct ExtendedRenderOptions {
    pub base: RenderOptions,
    pub max_fps: u32,
    pub patch_console: bool,
    pub debug_rainbow: bool,
    pub auto_scroll: bool,
}

impl Default for ExtendedRenderOptions {
    fn default() -> Self {
        Self {
            base: RenderOptions::default(),
            max_fps: 60,
            patch_console: false,
            debug_rainbow: false,
            auto_scroll: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extended_render_options_default() {
        let opts = ExtendedRenderOptions::default();
        assert_eq!(opts.max_fps, 60);
        assert!(opts.auto_scroll);
    }
}
