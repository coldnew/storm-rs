//! # storm-rs
//!
//! A high-performance terminal UI framework ported from TypeScript Storm to Rust.
//! Provides reactive terminal rendering with cell-level diffing, theming, and
//! a comprehensive component library.
//!
//! ## Features
//! - Cell-level diffing with minimal ANSI output
//! - Double-buffered screen rendering with damage tracking
//! - Full Unicode support with terminal width detection
//! - Theme system with 11 built-in presets
//! - Flexible layout engine (flexbox/grid)
//! - Input handling (keyboard, mouse, paste)
//! - Plugin and middleware system
//! - Animation and easing functions
//! - Focus management
//! - DevTools (profiler, inspector)
//! - SSH support for remote terminals
//! - Testing utilities with snapshot support
//! - JSX-like declarative syntax via `jsx!` macro
//!
//! ## Quick Start
//!
//! ```rust
//! use storm_rs::jsx;
//!
//! let tree = jsx! {
//!     <Box title="Hello" border>
//!         <Text bold>"Hello, storm-rs!"</Text>
//!         <Spacer />
//!         <Button focused>"Start"</Button>
//!     </Box>
//! };
//! println!("{}", tree.render());
//! ```
//!
//! ## JSX Syntax
//!
//! The `jsx!` macro provides real JSX angle-bracket syntax:
//!
//! ```rust,ignore
//! use storm_rs::jsx;
//!
//! let ui = jsx! {
//!     <Box title="Dashboard" border>
//!         <Text bold>"Welcome"</Text>
//!         <Divider />
//!         <Checkbox checked>"Enable logs"</Checkbox>
//!         <Spacer />
//!         <Button>"Start"</Button>
//!     </Box>
//! };
//! ```
//!
//! ## Examples
//!
//! Run the included examples:
//! - `cargo run --example hello_world` - Basic JSX demo
//! - `cargo run --example storm_website` - Full Storm website port with JSX
//! - `cargo run --example components_demo` - All components with JSX
//! - `cargo run --example widgets_demo` - AI/dev widgets with JSX
//! - `cargo run --example theme_demo` - Theme system with JSX
//! - `cargo run --example input_demo` - Input handling with JSX
//! - `cargo run --example parity_showcase_primitives` - Primitives showcase
//! - `cargo run --example parity_showcase_input` - Input showcase
//! - `cargo run --example parity_showcase_data` - Data display showcase
//!
//! ## Module Overview
//!
//! - [`core`] - Core engine: ScreenBuffer, DiffRenderer, ANSI encoding, types
//! - [`input`] - Input handling: keyboard, mouse, paste event parsing
//! - [`layout`] - Layout engine: flexbox and grid computation
//! - [`reconciler`] - Render pipeline and frame scheduling
//! - [`theme`] - Theme system with 11 presets and color utilities
//! - [`styles`] - Style system for text, layout, and container properties
//! - [`hooks`] - Hook utilities: state, animation, focus, input, search, etc.
//! - [`rsx`] - Declarative JSX/RSX macro and node tree
//! - [`testing`] - Testing utilities: mock input, render output, snapshots
//! - [`utils`] - Utility functions: color conversion, formatting, animation
//! - [`plugins`] - Plugin system for extending functionality
//! - [`devtools`] - Development tools: profiler, inspector
//! - [`ssh`] - SSH client and server support

pub mod components;
pub mod context;
pub mod core;
pub mod devtools;
pub mod hooks;
pub mod input;
pub mod layout;
pub mod plugins;
pub mod reconciler;
pub mod rsx;
pub mod ssh;
pub mod styles;
pub mod testing;
pub mod theme;
pub mod utils;
pub mod widgets;

// ── JSX macro ────────────────────────────────────────────────────────────────

pub use rsx::{render_rsx, RsxNode};
pub use storm_rs_macros::jsx;

// ── Core: types ──────────────────────────────────────────────────────────────

pub use core::types::parse_color;
pub use core::types::rgb;
pub use core::types::Attr;
pub use core::types::{is_rgb_color, rgb_b, rgb_g, rgb_r};
pub use core::types::{
    BorderChars, BorderStyle, Cell, Rect, Style, DEFAULT_COLOR, WIDE_CHAR_PLACEHOLDER,
};

// ── Core: rendering ─────────────────────────────────────────────────────────

pub use core::animation_scheduler::{Animation, AnimationScheduler, SpringAnimation, SpringConfig};
pub use core::backpressure::{BackpressureOptions, BackpressureStrategy, OutputBuffer};
pub use core::buffer::{RowView, ScreenBuffer};
pub use core::diff::{DiffRenderer, DiffResult, LinkRange, ScrollViewFrame};
pub use core::error_boundary::{ErrorBoundaryOptions, RenderError, RenderErrorBoundary};
pub use core::focus::{FocusManager, FocusState};
pub use core::guards::{
    clamp_dimension, validate_layout_props, MAX_BUFFER_HEIGHT, MAX_BUFFER_WIDTH, MAX_CHILDREN,
    MAX_LAYOUT_DEPTH,
};
pub use core::middleware::{
    AnsiStripMiddleware, Middleware, MiddlewareContext, MiddlewarePipeline, MiddlewarePriority,
    MiddlewareResult, OutputLimitMiddleware,
};
pub use core::plugin::{
    Plugin as CorePlugin, PluginContext as CorePluginContext, PluginEvent, PluginHook,
    PluginRegistry as CorePluginRegistry, PluginResult as CorePluginResult, PluginState,
};
pub use core::render_context::{ImageRegion, RenderContext, RenderMetrics};
pub use core::screen::{Screen, ScreenOptions};
pub use core::unicode::char_width;

// ── Core: accessibility / adaptive / i18n / personality ──────────────────────

pub use core::accessibility::{
    announce, contrast_ratio as a11y_contrast_ratio, detect_accessibility, meets_contrast,
    relative_luminance, AccessibilityOptions,
};
pub use core::adaptive::{
    adaptive_border, adaptive_char, best_color_depth as detect_best_color_depth,
    best_image_protocol, best_keyboard_protocol, create_adaptive_config, enable_kitty_keyboard,
    enable_sync_output, AdaptiveConfig, AdaptiveImageProtocol, ClipboardMethod,
    ColorDepth as AdaptiveColorDepth, KeyboardProtocol,
};
pub use core::aria::*;
pub use core::i18n::{
    en_locale, format_number, get_locale, get_registered_locales, plural, plural_ar, plural_en,
    plural_fr, plural_ja, plural_ru, register_locale, t, Locale, NumberFormat, PluralCategory,
    TextDirection,
};
pub use core::measurement::{get_boundingBox, get_height, get_width, hit_test, BoundingBox};
pub use core::personality::{
    create_personality, default_personality, hacker_preset, merge_personality, minimal_preset,
    playful_preset, PersonalityAnimation, PersonalityBorders, PersonalityInteraction,
    PersonalityTypography, StormPersonality,
};
pub use core::personality_presets::{get_preset, list_presets};
pub use core::resize_observer::{notify_resize_observers, ResizeObserver, ResizeObserverEntry};
pub use core::terminal_caps::{
    best_image_protocol_detailed, detect_image_caps, ImageProtocol as TerminalImageProtocol,
    TerminalImageCaps,
};
pub use core::terminal_detect::{detect_terminal, terminal_info, TerminalCapabilities};
pub use core::web_renderer::{WebRenderer, WebRendererOptions};

// ── Core: ANSI ───────────────────────────────────────────────────────────────

pub use core::ansi::{
    bg_color, cursor_back, cursor_down, cursor_forward, cursor_to, cursor_up, diff_sgr, fg_color,
    full_sgr, get_color_depth, rgb_to_16, rgb_to_256, scroll_down_n, scroll_up_n, set_color_depth,
    set_scroll_region, sgr_attrs, ColorDepth, ALT_SCREEN_ENTER, ALT_SCREEN_EXIT,
    BRACKETED_PASTE_DISABLE, BRACKETED_PASTE_ENABLE, CLEAR_DOWN, CLEAR_LINE, CLEAR_LINE_LEFT,
    CLEAR_LINE_RIGHT, CLEAR_SCREEN, CSI, CURSOR_HIDE, CURSOR_RESTORE, CURSOR_SAVE, CURSOR_SHOW,
    ESC, FOCUS_DISABLE, FOCUS_ENABLE, FOCUS_IN, FOCUS_OUT, MOUSE_DISABLE, MOUSE_DISABLE_ALL,
    MOUSE_ENABLE, MOUSE_ENABLE_ALL, PASTE_END, PASTE_START, RESET, RESET_SCROLL_REGION,
    SCROLL_DOWN, SCROLL_UP, SYNC_END, SYNC_START,
};

// ── Core: easing ─────────────────────────────────────────────────────────────

pub use core::easing::{
    ease_in_back, ease_in_cubic, ease_in_expo, ease_in_out_back, ease_in_out_cubic,
    ease_in_out_expo, ease_in_out_quad, ease_in_out_quart, ease_in_quad, ease_in_quart,
    ease_out_back, ease_out_cubic, ease_out_expo, ease_out_quad, ease_out_quart, interpolate,
    linear, spring, Easing, EasingFunction,
};

// ── Input ────────────────────────────────────────────────────────────────────

pub use input::keyboard::parse_keys;
pub use input::manager::InputManager;
pub use input::mouse::{is_incomplete_mouse_sequence, parse_mouse_sequence};
pub use input::types::{
    InputEvent, KeyEvent, KeyName, MouseAction, MouseButton, MouseEvent, PasteEvent,
};

// ── Layout ───────────────────────────────────────────────────────────────────

pub use layout::engine::{
    compute_layout, measure_natural_height, measure_natural_width, Align, AlignSelf, Display,
    FlexDirection, FlexWrap, GridAutoFlow, GridTrack, Justify, LayoutNode, LayoutProps,
    LayoutResult, Overflow, Position,
};

// ── Reconciler ───────────────────────────────────────────────────────────────

pub use reconciler::console_interceptor::{ConsoleInterceptor, ConsoleInterceptorOptions};
pub use reconciler::frame_scheduler::{FrameScheduler, SchedulerState};
pub use reconciler::host::HostConfig;
pub use reconciler::input_wiring::InputWiring;
pub use reconciler::paint::{
    paint_labeled_indicator, paint_panel, paint_styled_text, render_to_string, LayoutItem, Paint,
};
pub use reconciler::render::{render_tree_frame, TuiApp};
pub use reconciler::render_pipeline::RenderPipeline;
pub use reconciler::render_to_string::{
    render_to_string as render_to_string_full, render_to_string_with_diff, RenderToStringOptions,
    RenderToStringResult,
};
pub use reconciler::renderer::{
    intersect_clip, paint_border, paint_box_full, paint_button, paint_checkbox, paint_hline,
    paint_progress, paint_text_with_bg, BorderDimFlags, BorderSideFlags, ClipRect,
};
pub use reconciler::tree_renderer::{paint_tree, PaintResult as TreePaintResult};
pub use reconciler::types::{FrameOutput, RenderNode, RenderOptions, RenderTree};
pub use reconciler::use_effect_patch::{EffectRegistry, EffectScope};

// ── Theme ────────────────────────────────────────────────────────────────────

pub use theme::loader::{load_theme, parse_theme, save_theme};
pub use theme::provider::{
    default_theme_with_shades, ThemeContext, ThemeProvider, ThemeWithShades,
};
pub use theme::shades::{generate_shades, generate_theme_shades, ColorShades, ThemeShades};
pub use theme::spacing::{spacing_to_chars, SpacingToken};
pub use theme::utils::{deep_merge, is_plain_object};
pub use theme::validate::{
    validate_contrast, validate_theme, ThemeValidationError, ThemeValidationResult,
    ThemeValidationWarning,
};
pub use theme::{
    create_theme, create_theme_preset, default_colors, extend_theme, parse_theme_json,
    serialize_theme, ApprovalColors, AssistantColors, BrandColors, DiffColors, InputColors,
    Spacing, StormColors, SurfaceColors, SyntaxColors, SystemColors, TextColors, Theme,
    ThinkingColors, ToolColors, UserColors,
};

// ── Styles ───────────────────────────────────────────────────────────────────

pub use styles::{
    merge_box_styles, pick_layout_props, pick_style_props, ComponentDefaults,
    StormContainerStyleProps, StormLayoutStyleProps, StormTextStyleProps,
};

// ── Components ───────────────────────────────────────────────────────────────

pub use components::accordion::{Accordion, AccordionSection};
pub use components::alert::{Alert, AlertVariant};
pub use components::animate_presence::{AnimatePresence, PresenceMode, PresenceState};
pub use components::area_chart::AreaChart;
pub use components::avatar::Avatar;
pub use components::badge::{Badge, BadgeVariant};
pub use components::bar_chart::BarChart;
pub use components::box_component::{BoxComponent, BoxProps};
pub use components::breadcrumb::Breadcrumb;
pub use components::button::{Button, ButtonProps, ButtonState};
pub use components::calendar::Calendar;
pub use components::canvas::{Canvas, CanvasEdge, CanvasNode};
pub use components::card::Card;
pub use components::chat_input::ChatInput;
pub use components::checkbox::Checkbox;
pub use components::collapsible::Collapsible;

pub use components::command_palette::{CommandItem, CommandPalette};
pub use components::confirm_dialog::ConfirmDialog;
pub use components::content_switcher::ContentSwitcher;
pub use components::data_grid::DataGrid;
pub use components::date_picker::DatePicker;
pub use components::definition_list::DefinitionList;
pub use components::diagram::{Diagram, DiagramEdge, DiagramLayout, DiagramNode};
pub use components::diff_view::{DiffLine, DiffView, DiffViewMode};
pub use components::digits::{Digits, DigitsStyle};
pub use components::directory_tree::{DirectoryNode, DirectoryTree};
pub use components::divider::{Divider, DividerStyle};
pub use components::file_picker::FilePicker;
pub use components::focus_group::FocusGroup;
pub use components::footer::Footer;
pub use components::form::{Form, FormField};
pub use components::gauge::{Gauge, GaugeStyle};
pub use components::glow_text::GlowText;
pub use components::gradient::{Gradient, GradientDirection};
pub use components::gradient_border::GradientBorder;
pub use components::gradient_progress::{GradientProgress, ProgressPalette};
pub use components::header::Header;
pub use components::heading::Heading;
pub use components::heatmap::Heatmap;
pub use components::help_panel::HelpPanel;
pub use components::histogram::Histogram;
pub use components::image::{Image, ImageFit, ImageProtocol};
pub use components::inline_diff::InlineDiff;
pub use components::kbd::Kbd;
pub use components::keyboard_help::KeyboardHelp;
pub use components::line_chart::LineChart;
pub use components::link::Link;
pub use components::list_view::{ListView, ListViewItem};
pub use components::loading_indicator::LoadingIndicator;
pub use components::markdown::Markdown;
pub use components::markdown_viewer::MarkdownViewer;
pub use components::masked_input::MaskedInput;
pub use components::menu::Menu;
pub use components::modal::Modal;
pub use components::newline::Newline;
pub use components::option_list::OptionList;
pub use components::ordered_list::{OrderedList, OrderedListItem};
pub use components::overlay::Overlay;
pub use components::paginator::Paginator;
pub use components::paragraph::Paragraph;
pub use components::placeholder::Placeholder;
pub use components::pretty::Pretty;
pub use components::progress_bar::{ProgressBar, ProgressBarStyle};
pub use components::radio_group::RadioGroup;
pub use components::reveal_transition::{RevealMaskMode, RevealMode, RevealTransition};
pub use components::rich_log::{LogLevel, RichLog, RichLogEntry};
pub use components::scatter_plot::{ScatterPlot, ScatterPoint};
pub use components::scroll_view::ScrollView;
pub use components::search_input::SearchInput;
pub use components::select::Select;
pub use components::select_input::SelectInput;
pub use components::selection_list::SelectionList;
pub use components::shadow::Shadow;
pub use components::spacer::Spacer;
pub use components::sparkline::Sparkline;
pub use components::spinner::{Spinner, SpinnerType};
pub use components::static_view::Static;
pub use components::status_message::{StatusMessage, StatusVariant};
pub use components::stepper::Stepper;
pub use components::stopwatch::Stopwatch;
pub use components::switch::Switch;
pub use components::tabbed_content::TabbedContent;
pub use components::table::{ColumnAlign, Table, TableColumn};
pub use components::tabs::Tabs;
pub use components::tag::Tag;
pub use components::text_area::TextArea;
pub use components::text_component::{TextComponent, TextProps, TextWrap};
pub use components::text_input::TextInput;
pub use components::timer::Timer;
pub use components::toast::{Toast, ToastLevel};
pub use components::tooltip::Tooltip;
pub use components::transition::{PresenceTransition, Transition, TransitionStage};
pub use components::tree::Tree;
pub use components::tree::TreeNode as ComponentTreeNode;
pub use components::unordered_list::UnorderedList;
pub use components::virtual_list::VirtualList;
pub use components::welcome::Welcome;

// ── Widgets ──────────────────────────────────────────────────────────────────

pub use widgets::approval_prompt::ApprovalPrompt;
pub use widgets::blink_dot::BlinkDot;
pub use widgets::command_block::CommandBlock;
pub use widgets::command_dropdown::CommandDropdown as WidgetCommandDropdown;
pub use widgets::context_window::ContextWindow;
pub use widgets::cost_tracker::CostTracker;
pub use widgets::message_bubble::{MessageBubble, MessageRole};
pub use widgets::model_badge::{ModelBadge, ModelInfo};
pub use widgets::operation_tree::{OperationTree, TreeAction, TreeNode as WidgetTreeNode};
pub use widgets::performance_hud::{Metric, PerformanceHUD};
pub use widgets::shimmer_text::ShimmerText;
pub use widgets::status_line::{StatusLevel, StatusLine};
pub use widgets::streaming_text::{StreamingText, StreamingTextProps};
pub use widgets::syntax_highlight::{SyntaxHighlight, SyntaxLanguage};
pub use widgets::token_stream::TokenStream;

// ── Hooks ────────────────────────────────────────────────────────────────────

pub use hooks::key_utils::*;
pub use hooks::use_accessibility::AccessibilityHook;
pub use hooks::use_adaptive::AdaptiveHook;
pub use hooks::use_animation::{AnimationHook, AnimationState};
pub use hooks::use_announce::{AnnounceHook, Politeness};
pub use hooks::use_app::AppHook;
pub use hooks::use_async_cleanup::AsyncCleanupHook;
pub use hooks::use_async_loader::{AsyncLoaderHook, AsyncState};
pub use hooks::use_batch_action::BatchActionHook;
pub use hooks::use_buffer::BufferHook;
pub use hooks::use_cleanup::CleanupHook;
pub use hooks::use_clipboard::ClipboardHook;
pub use hooks::use_collapsible_content::CollapsibleContentHook;
pub use hooks::use_colors::ColorsHook;
pub use hooks::use_command_palette::CommandPaletteHook;
pub use hooks::use_confirm::{ConfirmHook, ConfirmState};
pub use hooks::use_confirm_action::ConfirmActionHook;
pub use hooks::use_context_menu::{ContextMenuHook, MenuItem as ContextMenuItem};
pub use hooks::use_copy_paste_buffer::CopyPasteBufferHook;
pub use hooks::use_drag_reorder::DragReorderHook;
pub use hooks::use_eased_interval::EasedIntervalHook;
pub use hooks::use_effect::{EffectHandle, EffectHook};
pub use hooks::use_focus::{FocusHook, FocusState as HookFocusState};
pub use hooks::use_focus_manager::FocusManagerHook;
pub use hooks::use_force_update::ForceUpdateHook;
pub use hooks::use_ghost_text::GhostTextHook;
pub use hooks::use_history::{HistoryHook, HistoryState};
pub use hooks::use_hotkey::{HotkeyBinding, HotkeyHook};
pub use hooks::use_imperative_animation::ImperativeAnimationHook;
pub use hooks::use_infinite_scroll::InfiniteScrollHook;
pub use hooks::use_inline_prompt::InlinePromptHook;
pub use hooks::use_input::{InputHook, InputState};
pub use hooks::use_interval::{IntervalHandle, IntervalHook};
pub use hooks::use_key_chord::KeyChordHook;
pub use hooks::use_locale::LocaleHook;
pub use hooks::use_measure::{MeasureHook, MeasureState};
pub use hooks::use_mode_cycler::ModeCyclerHook;
pub use hooks::use_mouse::MouseHook;
pub use hooks::use_multi_select::MultiSelectHook;
pub use hooks::use_notification::{Notification, NotificationHook, NotificationLevel};
pub use hooks::use_paste::PasteHook;
pub use hooks::use_persistent_state::PersistentStateHook;
pub use hooks::use_phase_timer::{Phase, PhaseTimerHook};
pub use hooks::use_scroll::{ScrollHook, ScrollState};
pub use hooks::use_search_filter::{SearchHook, SearchState};
pub use hooks::use_state::{StateHook, StateRef};
pub use hooks::use_timeout::{TimeoutHandle, TimeoutHook};

// ── DevTools ─────────────────────────────────────────────────────────────────

pub use devtools::accessibility_audit::{
    AccessibilityAudit, AccessibilityViolation, AuditOptions, AuditReport, ViolationKind,
};
pub use devtools::crash_log::{write_manual_crash_log, CrashLogData, CrashLogOptions};
pub use devtools::devtools_overlay::{DevToolsOverlay, DevToolsOverlayOptions, DevToolsPanel};
pub use devtools::enable::{enable_dev_tools, DevToolsHandle, EnableDevToolsOptions, KeyAction};
pub use devtools::event_logger::{EventKind, EventLogger, LoggedEvent};
pub use devtools::inspector::{Inspector, InspectorNode};
pub use devtools::performance_monitor::{PerformanceMetrics, PerformanceMonitor};
pub use devtools::profiler::{ProfileEntry, Profiler};
pub use devtools::profiler_registry::{
    clear_active_profiler, has_active_profiler, set_active_profiler, with_active_profiler,
};
pub use devtools::render_heatmap::{HeatmapOptions, HeatmapStats, RenderHeatmap};
pub use devtools::time_travel::{FrameSnapshot, FrameTrigger, TimeTravel, TimeTravelState};
pub use devtools::tree_view::serialize_tree;

// ── Utils ────────────────────────────────────────────────────────────────────

pub use utils::animate::{animate, AnimationOptions, EasingFunction as UtilsEasingFunction};
pub use utils::braille_canvas::{BrailleCanvas, BRAILLE_BASE};
pub use utils::color::{
    blend_colors, contrast_ratio as color_contrast_ratio, hex_to_rgb, luminance, rgb_to_ansi,
    rgb_to_hex,
};
pub use utils::format::{fmt_bytes, fmt_duration, fmt_number};
pub use utils::navigation::{compute_scroll_window, find_first_navigable, find_next_navigable};
pub use utils::table_render::{
    build_row_line, compute_column_widths, compute_virtual_window, header_text_with_sort,
    ColumnWidthInput, VirtualWindow,
};

// ── Testing ──────────────────────────────────────────────────────────────────

pub use testing::{
    compare_snapshots, create_snapshot, create_svg_snapshot, fire_key_event, fire_text_event,
    load_snapshot, save_snapshot, MockInputManager, RenderOutput, StormMatchers, TestInputManager,
};

// ── Plugins ──────────────────────────────────────────────────────────────────

pub use plugins::{
    auto_scroll::AutoScrollPlugin, auto_scroll::ScrollAction, compact_mode::CompactModePlugin,
    screenshot::ScreenshotPlugin, status_bar::StatusBarPlugin, status_bar::StatusBarSegment,
    vim_mode::VimModePlugin, PluginContext, PluginRegistry, PluginResult, StormPlugin,
};

// ── SSH ──────────────────────────────────────────────────────────────────────

pub use ssh::{SSHOptions, SSHServer, SSHSession, SSHState};

// ── Context ─────────────────────────────────────────────────────────────────

pub use context::{
    use_tui, use_tui_mut, ClearCallback, CommitTextCallback, ExitCallback, FlushSyncCallback,
    RequestRenderCallback, SharedTuiContext, TuiContext, TuiContextBuilder, TuiProvider,
};
