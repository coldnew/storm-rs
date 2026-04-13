//! DevTools module for debugging and profiling Storm applications.

pub mod accessibility_audit;
pub mod crash_log;
pub mod devtools_overlay;
pub mod enable;
pub mod event_logger;
pub mod inspector;
pub mod performance_monitor;
pub mod profiler;
pub mod profiler_registry;
pub mod render_heatmap;
pub mod time_travel;
pub mod tree_view;

pub use accessibility_audit::{
    AccessibilityAudit, AccessibilityViolation, AuditOptions, AuditReport, ViolationKind,
};
pub use crash_log::{write_manual_crash_log, CrashLogData, CrashLogOptions};
pub use devtools_overlay::{DevToolsOverlay, DevToolsOverlayOptions, DevToolsPanel};
pub use enable::{enable_dev_tools, DevToolsHandle, EnableDevToolsOptions, KeyAction};
pub use event_logger::{EventKind, EventLogger, LoggedEvent};
pub use inspector::{Inspector, InspectorNode};
pub use performance_monitor::{PerformanceMetrics, PerformanceMonitor};
pub use profiler::{ProfileEntry, Profiler};
pub use profiler_registry::{
    clear_active_profiler, has_active_profiler, set_active_profiler, with_active_profiler,
};
pub use render_heatmap::{HeatmapOptions, HeatmapStats, RenderHeatmap};
pub use time_travel::{FrameSnapshot, FrameTrigger, TimeTravel, TimeTravelState};
pub use tree_view::serialize_tree;
