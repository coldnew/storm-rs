//! Utility functions for Storm framework.

pub mod animate;
pub mod braille_canvas;
pub mod chart_helpers;
pub mod color;
pub mod date;
pub mod focus_chars;
pub mod format;
pub mod highlight;
pub mod navigation;
pub mod sparkline_utils;
pub mod table_render;
pub mod theme_maps;
pub mod tree_sitter;

pub use animate::{animate, AnimationOptions, EasingFunction};
pub use braille_canvas::{BrailleCanvas, BRAILLE_BASE};
pub use chart_helpers::{compute_data_bounds, lerp_color, map_to_range, normalize_data};
pub use color::{blend_colors, contrast_ratio, hex_to_rgb, luminance, rgb_to_ansi, rgb_to_hex};
pub use date::{get_days_in_month, get_first_day_of_week, MONTH_NAMES, MONTH_SHORT};
pub use focus_chars::focus_char;
pub use format::{fmt_bytes, fmt_duration, fmt_number};
pub use highlight::{highlight_line, SyntaxToken};
pub use navigation::{compute_scroll_window, find_first_navigable, find_next_navigable};
pub use sparkline_utils::{mini_sparkline, SPARK_CHARS};
pub use table_render::{
    build_row_line, compute_column_widths, compute_virtual_window, header_text_with_sort,
    ColumnWidthInput, VirtualWindow,
};
pub use theme_maps::{get_dialog_type_colors, get_dialog_variant_colors, get_type_colors, get_variant_colors};
pub use tree_sitter::{classify_node_type, map_language, TreeSitterToken, TokenType};
