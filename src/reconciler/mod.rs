//! Reconciler module for render pipeline and frame scheduling.

pub mod console_interceptor;
pub mod frame_scheduler;
pub mod host;
pub mod input_wiring;
pub mod paint;
pub mod render;
pub mod render_pipeline;
pub mod render_to_string;
pub mod render_types;
pub mod renderer;
pub mod tree_renderer;
pub mod types;
pub mod use_effect_patch;

pub use console_interceptor::{ConsoleInterceptor, ConsoleInterceptorOptions};
pub use frame_scheduler::{FrameScheduler, SchedulerState};
pub use host::HostConfig;
pub use input_wiring::InputWiring;
pub use paint::{
    paint_labeled_indicator, paint_panel, paint_styled_text, render_to_string, LayoutItem, Paint,
};
pub use render::{render_tree_frame, TuiApp};
pub use render_pipeline::RenderPipeline;
pub use render_to_string::{
    render_to_string as render_to_string_full, render_to_string_with_diff, RenderToStringOptions,
    RenderToStringResult,
};
pub use render_types::{ExtendedRenderOptions, FullRenderMetrics};
pub use render_types::{FrameOutput, RenderNode, RenderOptions, RenderTree};
pub use renderer::{
    intersect_clip, paint_background_pattern, paint_border, paint_box_full, paint_button,
    paint_checkbox, paint_hline, paint_progress, paint_scrollbar, paint_styled_runs,
    paint_text_with_bg, wrap_text, BackgroundPattern, BackgroundPatternType, BorderDimFlags,
    BorderSideFlags, ClipRect, StyledRun, WrapMode, TAG_BOX, TAG_OVERLAY, TAG_SCROLL_VIEW,
    TAG_TEXT, TAG_TEXT_INPUT,
};
pub use tree_renderer::{paint_tree, PaintResult};
pub use use_effect_patch::{EffectRegistry, EffectScope};
