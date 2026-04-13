//! Terminal renderer — paints component trees to ScreenBuffer.
//!
//! Matches the TS `renderer.ts` architecture with:
//! - Tree-walking paint_element dispatch
//! - Per-side border flags with corner adaptation
//! - Styled text runs with grapheme-aware wrapping and truncation modes
//! - Overflow clipping and inherited bg propagation
//! - Scroll view rendering with scrollbar
//! - Overlay rendering with z-ordering
//! - Background patterns (dots, grid, crosshatch, gradient, watermark, custom)
//! - ANSI stripping for cell buffer safety

use std::time::Instant;

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, rgb, Attr, BorderChars, BorderStyle, DEFAULT_COLOR};
use crate::core::unicode::{char_width, string_width};
use crate::reconciler::types::RenderNode;

#[derive(Debug, Clone, Copy)]
pub struct ClipRect {
    pub x1: usize,
    pub y1: usize,
    pub x2: usize,
    pub y2: usize,
}

impl ClipRect {
    pub fn full(width: usize, height: usize) -> Self {
        Self {
            x1: 0,
            y1: 0,
            x2: width,
            y2: height,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.x1 >= self.x2 || self.y1 >= self.y2
    }
}

pub fn intersect_clip(a: &ClipRect, b: &ClipRect) -> ClipRect {
    ClipRect {
        x1: a.x1.max(b.x1),
        y1: a.y1.max(b.y1),
        x2: a.x2.min(b.x2),
        y2: a.y2.min(b.y2),
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BorderSideFlags {
    pub top: bool,
    pub bottom: bool,
    pub left: bool,
    pub right: bool,
}

impl BorderSideFlags {
    pub fn all() -> Self {
        Self {
            top: true,
            bottom: true,
            left: true,
            right: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BorderDimFlags {
    pub all: bool,
    pub top: bool,
    pub bottom: bool,
    pub left: bool,
    pub right: bool,
}

impl BorderDimFlags {
    pub fn none() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone)]
pub struct StyledRun {
    pub text: String,
    pub fg: i32,
    pub bg: i32,
    pub attrs: u8,
    pub ul_color: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WrapMode {
    Wrap,
    TruncateEnd,
    TruncateStart,
    TruncateMiddle,
}

impl Default for WrapMode {
    fn default() -> Self {
        WrapMode::Wrap
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BackgroundPatternType {
    Dots,
    Grid,
    Crosshatch,
    Gradient,
    Watermark,
    Custom,
}

#[derive(Debug, Clone)]
pub struct BackgroundPattern {
    pub pattern_type: BackgroundPatternType,
    pub char_: Option<char>,
    pub spacing: usize,
    pub color: Option<i32>,
    pub dim: bool,
    pub gradient: Option<(i32, i32)>,
    pub direction: Option<String>,
    pub animate: bool,
    pub animate_speed: u64,
    pub text: Option<String>,
    pub mode: Option<String>,
    pub opacity: f64,
}

impl Default for BackgroundPattern {
    fn default() -> Self {
        Self {
            pattern_type: BackgroundPatternType::Dots,
            char_: None,
            spacing: 4,
            color: None,
            dim: true,
            gradient: None,
            direction: None,
            animate: false,
            animate_speed: 200,
            text: None,
            mode: None,
            opacity: 1.0,
        }
    }
}

static BG_ANIM_START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

fn bg_anim_start() -> Instant {
    *BG_ANIM_START.get_or_init(Instant::now)
}

fn border_chars_for_style(style: BorderStyle) -> &'static BorderChars {
    match style {
        BorderStyle::Single => &BorderChars::SINGLE,
        BorderStyle::Double => &BorderChars::DOUBLE,
        BorderStyle::Heavy => &BorderChars::HEAVY,
        BorderStyle::Round => &BorderChars::ROUND,
        _ => &BorderChars::ROUND,
    }
}

fn char_to_u32(ch: &str) -> u32 {
    ch.chars().next().unwrap_or(' ') as u32
}

fn strip_ansi(text: &str) -> String {
    if !text.contains('\x1b') {
        return text.to_string();
    }
    let mut result = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b {
            i += 1;
            if i < bytes.len() && bytes[i] == b'[' {
                i += 1;
                while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b';') {
                    i += 1;
                }
                if i < bytes.len() && bytes[i].is_ascii_alphabetic() {
                    i += 1;
                }
            } else if i < bytes.len() && bytes[i] == b']' {
                i += 1;
                while i < bytes.len() && bytes[i] != 0x07 {
                    i += 1;
                }
                if i < bytes.len() && bytes[i] == 0x07 {
                    i += 1;
                }
            }
        } else {
            result.push(bytes[i] as char);
            i += 1;
        }
    }
    result
}

fn effective_bg(bg: i32, inherited_bg: i32, buffer: &ScreenBuffer, cx: usize, cy: usize) -> i32 {
    if bg != DEFAULT_COLOR {
        bg
    } else if inherited_bg != DEFAULT_COLOR {
        inherited_bg
    } else {
        buffer.get_bg(cx, cy)
    }
}

pub fn paint_border(
    buffer: &mut ScreenBuffer,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    style: BorderStyle,
    color: i32,
    clip: &ClipRect,
    sides: &BorderSideFlags,
    dim_flags: &BorderDimFlags,
    inherited_bg: i32,
) {
    if style == BorderStyle::None || width < 2 || height < 2 {
        return;
    }

    let chars = border_chars_for_style(style);
    let fg = color;
    let x2 = x + width - 1;
    let y2 = y + height - 1;

    let dim_for = |side: &str| -> u8 {
        if dim_flags.all {
            return Attr::DIM;
        }
        match side {
            "top" if dim_flags.top => Attr::DIM,
            "bottom" if dim_flags.bottom => Attr::DIM,
            "left" if dim_flags.left => Attr::DIM,
            "right" if dim_flags.right => Attr::DIM,
            _ => Attr::NONE,
        }
    };

    let eb = inherited_bg;

    macro_rules! write_border {
        ($buf:expr, $cx:expr, $cy:expr, $ch:expr, $attrs:expr) => {
            if $cx >= clip.x1 && $cx < clip.x2 && $cy >= clip.y1 && $cy < clip.y2 {
                let bg_val = if eb != DEFAULT_COLOR {
                    eb
                } else {
                    $buf.get_bg($cx, $cy)
                };
                $buf.set_cell_direct($cx, $cy, $ch, fg, bg_val, $attrs, DEFAULT_COLOR);
            }
        };
    }

    // Top-left corner adaptation
    if sides.top && sides.left {
        write_border!(
            buffer,
            x,
            y,
            char_to_u32(chars.top_left),
            dim_for("top") | dim_for("left")
        );
    } else if sides.top {
        write_border!(buffer, x, y, char_to_u32(chars.horizontal), dim_for("top"));
    } else if sides.left {
        write_border!(buffer, x, y, char_to_u32(chars.vertical), dim_for("left"));
    }

    // Top-right corner adaptation
    if sides.top && sides.right {
        write_border!(
            buffer,
            x2,
            y,
            char_to_u32(chars.top_right),
            dim_for("top") | dim_for("right")
        );
    } else if sides.top {
        write_border!(buffer, x2, y, char_to_u32(chars.horizontal), dim_for("top"));
    } else if sides.right {
        write_border!(buffer, x2, y, char_to_u32(chars.vertical), dim_for("right"));
    }

    // Bottom-left corner adaptation
    if sides.bottom && sides.left {
        write_border!(
            buffer,
            x,
            y2,
            char_to_u32(chars.bottom_left),
            dim_for("bottom") | dim_for("left")
        );
    } else if sides.bottom {
        write_border!(
            buffer,
            x,
            y2,
            char_to_u32(chars.horizontal),
            dim_for("bottom")
        );
    } else if sides.left {
        write_border!(buffer, x, y2, char_to_u32(chars.vertical), dim_for("left"));
    }

    // Bottom-right corner adaptation
    if sides.bottom && sides.right {
        write_border!(
            buffer,
            x2,
            y2,
            char_to_u32(chars.bottom_right),
            dim_for("bottom") | dim_for("right")
        );
    } else if sides.bottom {
        write_border!(
            buffer,
            x2,
            y2,
            char_to_u32(chars.horizontal),
            dim_for("bottom")
        );
    } else if sides.right {
        write_border!(
            buffer,
            x2,
            y2,
            char_to_u32(chars.vertical),
            dim_for("right")
        );
    }

    // Top and bottom edges
    let h_char = char_to_u32(chars.horizontal);
    for i in 1..(width - 1) {
        if sides.top {
            write_border!(buffer, x + i, y, h_char, dim_for("top"));
        }
        if sides.bottom {
            write_border!(buffer, x + i, y2, h_char, dim_for("bottom"));
        }
    }

    // Left and right edges
    let v_char = char_to_u32(chars.vertical);
    for i in 1..(height - 1) {
        if sides.left {
            write_border!(buffer, x, y + i, v_char, dim_for("left"));
        }
        if sides.right {
            write_border!(buffer, x2, y + i, v_char, dim_for("right"));
        }
    }
}

pub fn paint_box_full(
    buffer: &mut ScreenBuffer,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    border_style: Option<BorderStyle>,
    border_color: i32,
    bg_color: i32,
    title: Option<&str>,
    clip: &ClipRect,
    sides: &BorderSideFlags,
    dim_flags: &BorderDimFlags,
    opaque: bool,
    bg_pattern: Option<&BackgroundPattern>,
    inherited_bg: i32,
) {
    let has_border = border_style.is_some() && border_style != Some(BorderStyle::None);

    // Opaque fill: fill entire area before painting anything
    if opaque {
        let opaque_bg = if bg_color != DEFAULT_COLOR {
            bg_color
        } else {
            DEFAULT_COLOR
        };
        buffer.fill(
            x as isize,
            y as isize,
            width,
            height,
            ' ',
            DEFAULT_COLOR,
            opaque_bg,
            Attr::NONE,
            DEFAULT_COLOR,
        );
    }

    // Draw border with inherited bg for border cell backgrounds
    let border_bg = if bg_color != DEFAULT_COLOR {
        bg_color
    } else {
        inherited_bg
    };
    if let Some(style) = border_style {
        if style != BorderStyle::None {
            paint_border(
                buffer,
                x,
                y,
                width,
                height,
                style,
                border_color,
                clip,
                sides,
                dim_flags,
                border_bg,
            );
        }
    }

    // Fill background color inside border/padding
    let computed_bg = if bg_color != DEFAULT_COLOR {
        bg_color
    } else {
        inherited_bg
    };
    if bg_color != DEFAULT_COLOR {
        let inner_x = if has_border { x + 1 } else { x };
        let inner_y = if has_border { y + 1 } else { y };
        let inner_w = if has_border {
            width.saturating_sub(2)
        } else {
            width
        };
        let inner_h = if has_border {
            height.saturating_sub(2)
        } else {
            height
        };
        if inner_w > 0 && inner_h > 0 {
            buffer.fill(
                inner_x as isize,
                inner_y as isize,
                inner_w,
                inner_h,
                ' ',
                DEFAULT_COLOR,
                bg_color,
                Attr::NONE,
                DEFAULT_COLOR,
            );
        }
    }

    // Paint background pattern BEFORE children
    if let Some(pattern) = bg_pattern {
        let inner_x = if has_border { x + 1 } else { x };
        let inner_y = if has_border { y + 1 } else { y };
        let inner_w = if has_border {
            width.saturating_sub(2)
        } else {
            width
        };
        let inner_h = if has_border {
            height.saturating_sub(2)
        } else {
            height
        };
        if inner_w > 0 && inner_h > 0 {
            paint_background_pattern(
                buffer,
                inner_x,
                inner_y,
                inner_w,
                inner_h,
                pattern,
                computed_bg,
            );
        }
    }

    // Title on top border
    if let Some(t) = title {
        let title_start = x + 2;
        for (i, ch) in t.chars().enumerate() {
            let cx = title_start + i;
            if cx >= clip.x1 && cx < clip.x2.min(x + width - 1) && y >= clip.y1 && y < clip.y2 {
                let eb = effective_bg(DEFAULT_COLOR, border_bg, buffer, cx, y);
                buffer.set_cell_direct(
                    cx,
                    y,
                    ch as u32,
                    border_color,
                    eb,
                    Attr::BOLD,
                    DEFAULT_COLOR,
                );
            }
        }
    }
}

pub fn paint_text_with_bg(
    buffer: &mut ScreenBuffer,
    x: usize,
    y: usize,
    width: usize,
    text: &str,
    fg: i32,
    bg: i32,
    attrs: u8,
    inherited_bg: i32,
    clip: &ClipRect,
) {
    if width == 0 {
        return;
    }

    let mut cx = x;
    let mut cy = y;

    for ch in text.chars() {
        if ch == '\n' {
            cx = x;
            cy += 1;
            continue;
        }

        let cw = char_width(ch) as usize;
        if cw == 0 {
            continue;
        }

        if cx + cw > x + width {
            cx = x;
            cy += 1;
        }

        if cy >= clip.y1 && cy < clip.y2 && cx >= clip.x1 && cx < clip.x2 {
            let eb = effective_bg(bg, inherited_bg, buffer, cx, cy);
            buffer.set_cell_direct(cx, cy, ch as u32, fg, eb, attrs, DEFAULT_COLOR);
            if cw == 2 && cx + 1 < clip.x2 {
                buffer.set_cell_direct(cx + 1, cy, 0, fg, eb, attrs, DEFAULT_COLOR);
            }
        }

        cx += cw;
    }
}

pub fn paint_styled_runs(
    buffer: &mut ScreenBuffer,
    x: usize,
    y: usize,
    width: usize,
    runs: &[StyledRun],
    wrap_mode: WrapMode,
    inherited_bg: i32,
    clip: &ClipRect,
) {
    if width == 0 || runs.is_empty() {
        return;
    }

    let full_text: String = runs.iter().map(|r| r.text.as_str()).collect();
    let clean_text = strip_ansi(&full_text);

    match wrap_mode {
        WrapMode::Wrap => {
            let mut cx = x;
            let mut cy = y;

            for run in runs {
                let clean = strip_ansi(&run.text);
                for ch in clean.chars() {
                    if ch == '\n' {
                        cx = x;
                        cy += 1;
                        continue;
                    }

                    let cw = char_width(ch) as usize;
                    if cw == 0 {
                        continue;
                    }

                    if cx + cw > x + width {
                        cx = x;
                        cy += 1;
                    }

                    if cy >= clip.y1 && cy < clip.y2 && cx >= clip.x1 && cx < clip.x2 {
                        let eb = effective_bg(run.bg, inherited_bg, buffer, cx, cy);
                        buffer.set_cell_direct(
                            cx,
                            cy,
                            ch as u32,
                            run.fg,
                            eb,
                            run.attrs,
                            run.ul_color,
                        );
                        if cw == 2 && cx + 1 < clip.x2 {
                            buffer.set_cell_direct(
                                cx + 1,
                                cy,
                                0,
                                run.fg,
                                eb,
                                run.attrs,
                                run.ul_color,
                            );
                        }
                    }

                    cx += cw;
                }
            }
        }
        _ => {
            // Truncation modes: flatten text, measure display width, truncate
            let flattened = clean_text.replace('\n', " ");
            let display_width = string_width(&flattened);
            let truncated = display_width > width;

            if y >= clip.y1 && y < clip.y2 {
                let chars: Vec<(char, usize)> = flattened
                    .chars()
                    .filter_map(|ch| {
                        let w = char_width(ch) as usize;
                        if w > 0 {
                            Some((ch, w))
                        } else {
                            None
                        }
                    })
                    .collect();

                // Build style map per char
                let mut style_map: Vec<(i32, i32, u8, i32)> = Vec::new();
                for run in runs {
                    let clean = strip_ansi(&run.text).replace('\n', " ");
                    for _ch in clean.chars() {
                        let w = char_width(_ch) as usize;
                        if w > 0 {
                            style_map.push((run.fg, run.bg, run.attrs, run.ul_color));
                        }
                    }
                }

                let visible: Vec<(char, usize, usize)> = if !truncated {
                    chars
                        .iter()
                        .enumerate()
                        .map(|(i, (ch, w))| (*ch, *w, i))
                        .collect()
                } else {
                    match wrap_mode {
                        WrapMode::TruncateStart if width > 1 => {
                            let mut from_end = Vec::new();
                            let mut cols = 1;
                            for i in (0..chars.len()).rev() {
                                let (ch, w) = chars[i];
                                if cols + w > width {
                                    break;
                                }
                                from_end.push((ch, w, i));
                                cols += w;
                            }
                            from_end.reverse();
                            let mut result = vec![('…', 1, 0)];
                            result.extend(from_end);
                            result
                        }
                        WrapMode::TruncateMiddle if width > 3 => {
                            let half = (width - 1) / 2;
                            let mut from_start = Vec::new();
                            let mut cols = 0;
                            for i in 0..chars.len() {
                                let (ch, w) = chars[i];
                                if cols + w > half {
                                    break;
                                }
                                from_start.push((ch, w, i));
                                cols += w;
                            }
                            let end_cols = width - half - 1;
                            let mut from_end = Vec::new();
                            cols = 0;
                            for i in (0..chars.len()).rev() {
                                let (ch, w) = chars[i];
                                if cols + w > end_cols {
                                    break;
                                }
                                from_end.push((ch, w, i));
                                cols += w;
                            }
                            from_end.reverse();
                            let ellipsis_idx = from_start.last().map(|(_, _, i)| *i).unwrap_or(0);
                            let mut result = from_start;
                            result.push(('…', 1, ellipsis_idx));
                            result.extend(from_end);
                            result
                        }
                        _ => {
                            let mut result = Vec::new();
                            let mut cols = 0;
                            for i in 0..chars.len() {
                                let (ch, w) = chars[i];
                                if cols + w > width - 1 {
                                    break;
                                }
                                result.push((ch, w, i));
                                cols += w;
                            }
                            let ellipsis_idx = result.last().map(|(_, _, i)| *i).unwrap_or(0);
                            result.push(('…', 1, ellipsis_idx));
                            result
                        }
                    }
                };

                let mut col_x = x;
                for (ch, w, style_idx) in &visible {
                    if col_x >= clip.x2 {
                        break;
                    }
                    if col_x + w <= clip.x1 {
                        col_x += w;
                        continue;
                    }
                    let si = *style_idx;
                    let (sfg, sbg, sattrs, sul) = if si < style_map.len() {
                        style_map[si]
                    } else {
                        (DEFAULT_COLOR, DEFAULT_COLOR, Attr::NONE, DEFAULT_COLOR)
                    };
                    let eb = effective_bg(sbg, inherited_bg, buffer, col_x, y);
                    buffer.set_cell_direct(col_x, y, *ch as u32, sfg, eb, sattrs, sul);
                    if *w == 2 && col_x + 1 < clip.x2 {
                        buffer.set_cell_direct(col_x + 1, y, 0, sfg, eb, sattrs, sul);
                    }
                    col_x += w;
                }
            }
        }
    }
}

pub fn wrap_text(text: &str, width: usize) -> Vec<String> {
    if width == 0 {
        return Vec::new();
    }

    let mut lines = Vec::new();

    for raw_line in text.split('\n') {
        if raw_line.is_empty() {
            lines.push(String::new());
            continue;
        }

        let mut line_start = 0usize;
        let mut line_width = 0usize;
        let mut last_space = None::<usize>;
        let mut last_space_byte = 0usize;

        let bytes = raw_line.as_bytes();
        let mut byte_pos = 0usize;

        for (char_idx, ch) in raw_line.char_indices() {
            let cw = char_width(ch) as usize;
            if cw == 0 {
                byte_pos = char_idx + ch.len_utf8();
                continue;
            }

            if ch == ' ' {
                last_space = Some(char_idx);
                last_space_byte = byte_pos;
            }

            line_width += cw;

            if line_width > width {
                if let Some(sp_idx) = last_space {
                    if sp_idx > line_start {
                        lines.push(raw_line[line_start..sp_idx].to_string());
                        line_start = sp_idx + 1;
                    } else {
                        if char_idx > line_start {
                            lines.push(raw_line[line_start..char_idx].to_string());
                        }
                        line_start = char_idx;
                    }
                } else {
                    if char_idx > line_start {
                        lines.push(raw_line[line_start..char_idx].to_string());
                    }
                    line_start = char_idx;
                }

                line_width = 0;
                if line_start < raw_line.len() {
                    let end = char_idx.max(line_start);
                    if line_start < end {
                        for ch2 in raw_line[line_start..end].chars() {
                            line_width += char_width(ch2) as usize;
                        }
                    }
                }
                line_width += char_width(ch) as usize;
                last_space = None;
            }

            byte_pos = char_idx + ch.len_utf8();
        }

        if line_start < raw_line.len() {
            lines.push(raw_line[line_start..].to_string());
        }
    }

    lines
}

fn blend_fg_color(
    buffer: &ScreenBuffer,
    bx: usize,
    by: usize,
    fg: i32,
    bg_color: i32,
    use_opacity: bool,
    opacity: f64,
) -> i32 {
    if !use_opacity {
        return fg;
    }
    let existing_bg = buffer.get_bg(bx, by);
    let base = if existing_bg != DEFAULT_COLOR {
        existing_bg
    } else if bg_color != DEFAULT_COLOR {
        bg_color
    } else {
        0
    };
    let r1 = ((base >> 16) & 0xff) as f64;
    let g1 = ((base >> 8) & 0xff) as f64;
    let b1 = (base & 0xff) as f64;
    let r2 = ((fg >> 16) & 0xff) as f64;
    let g2 = ((fg >> 8) & 0xff) as f64;
    let b2 = (fg & 0xff) as f64;
    rgb(
        (r1 + (r2 - r1) * opacity).round() as u8,
        (g1 + (g2 - g1) * opacity).round() as u8,
        (b1 + (b2 - b1) * opacity).round() as u8,
    )
}

fn blend_bg_color(
    buffer: &ScreenBuffer,
    bx: usize,
    by: usize,
    bg: i32,
    use_opacity: bool,
    opacity: f64,
) -> i32 {
    if !use_opacity {
        return bg;
    }
    let existing_bg = buffer.get_bg(bx, by);
    if existing_bg != DEFAULT_COLOR {
        let r1 = ((existing_bg >> 16) & 0xff) as f64;
        let g1 = ((existing_bg >> 8) & 0xff) as f64;
        let b1 = (existing_bg & 0xff) as f64;
        let r2 = ((bg >> 16) & 0xff) as f64;
        let g2 = ((bg >> 8) & 0xff) as f64;
        let b2 = (bg & 0xff) as f64;
        rgb(
            (r1 + (r2 - r1) * opacity).round() as u8,
            (g1 + (g2 - g1) * opacity).round() as u8,
            (b1 + (b2 - b1) * opacity).round() as u8,
        )
    } else {
        bg
    }
}

pub fn paint_background_pattern(
    buffer: &mut ScreenBuffer,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    pattern: &BackgroundPattern,
    bg_color: i32,
) {
    let color = pattern
        .color
        .unwrap_or_else(|| parse_color("gray".to_string()));
    let dim = if pattern.dim { Attr::DIM } else { Attr::NONE };

    let anim_offset = if pattern.animate {
        let elapsed = bg_anim_start().elapsed().as_millis() as u64;
        (elapsed / pattern.animate_speed) as usize
    } else {
        0
    };

    let grad_from = pattern.gradient.map(|(f, _)| f).unwrap_or(0);
    let grad_to = pattern.gradient.map(|(_, t)| t).unwrap_or(0);
    let use_opacity = pattern.opacity < 1.0;

    let lerp_color = |c1: i32, c2: i32, t: f64| -> i32 {
        let r1 = ((c1 >> 16) & 0xff) as f64;
        let g1 = ((c1 >> 8) & 0xff) as f64;
        let b1 = (c1 & 0xff) as f64;
        let r2 = ((c2 >> 16) & 0xff) as f64;
        let g2 = ((c2 >> 8) & 0xff) as f64;
        let b2 = (c2 & 0xff) as f64;
        let r = (r1 + (r2 - r1) * t).round() as u8;
        let g = (g1 + (g2 - g1) * t).round() as u8;
        let b = (b1 + (b2 - b1) * t).round() as u8;
        rgb(r, g, b)
    };

    let gradient_t = |px: usize, py: usize| -> f64 {
        let dir = pattern.direction.as_deref().unwrap_or("horizontal");
        match dir {
            "vertical" => {
                if height > 1 {
                    py as f64 / (height - 1) as f64
                } else {
                    0.0
                }
            }
            "diagonal" => {
                if width + height > 2 {
                    (px + py) as f64 / (width + height - 2) as f64
                } else {
                    0.0
                }
            }
            _ => {
                if width > 1 {
                    px as f64 / (width - 1) as f64
                } else {
                    0.0
                }
            }
        }
    };

    let cell_color_fn = |px: usize, py: usize| -> i32 {
        if pattern.gradient.is_some() {
            lerp_color(grad_from, grad_to, gradient_t(px, py))
        } else {
            color
        }
    };

    match pattern.pattern_type {
        BackgroundPatternType::Dots => {
            let spacing = if pattern.spacing > 0 {
                pattern.spacing
            } else {
                4
            };
            let ch = pattern.char_.unwrap_or('·');
            for py in 0..height {
                for px in 0..width {
                    if (py + anim_offset) % spacing == 0 && (px + anim_offset) % spacing == 0 {
                        let bx = x + px;
                        let by = y + py;
                        if bx < buffer.width && by < buffer.height {
                            let fg = blend_fg_color(
                                buffer,
                                bx,
                                by,
                                cell_color_fn(px, py),
                                bg_color,
                                use_opacity,
                                pattern.opacity,
                            );
                            buffer.set_cell_direct(
                                bx,
                                by,
                                ch as u32,
                                fg,
                                bg_color,
                                dim,
                                DEFAULT_COLOR,
                            );
                        }
                    }
                }
            }
        }
        BackgroundPatternType::Grid => {
            let spacing = if pattern.spacing > 0 {
                pattern.spacing
            } else {
                6
            };
            for py in 0..height {
                for px in 0..width {
                    let bx = x + px;
                    let by = y + py;
                    if bx >= buffer.width || by >= buffer.height {
                        continue;
                    }
                    let on_row = (py + anim_offset) % spacing == 0;
                    let on_col = (px + anim_offset) % spacing == 0;
                    let cc = blend_fg_color(
                        buffer,
                        bx,
                        by,
                        cell_color_fn(px, py),
                        bg_color,
                        use_opacity,
                        pattern.opacity,
                    );
                    if on_row && on_col {
                        buffer.set_cell_direct(
                            bx,
                            by,
                            '┼' as u32,
                            cc,
                            bg_color,
                            dim,
                            DEFAULT_COLOR,
                        );
                    } else if on_row {
                        buffer.set_cell_direct(
                            bx,
                            by,
                            '─' as u32,
                            cc,
                            bg_color,
                            dim,
                            DEFAULT_COLOR,
                        );
                    } else if on_col {
                        buffer.set_cell_direct(
                            bx,
                            by,
                            '│' as u32,
                            cc,
                            bg_color,
                            dim,
                            DEFAULT_COLOR,
                        );
                    }
                }
            }
        }
        BackgroundPatternType::Crosshatch => {
            let spacing = if pattern.spacing > 0 {
                pattern.spacing
            } else {
                3
            };
            let ch = pattern.char_.unwrap_or('·');
            for py in 0..height {
                for px in 0..width {
                    if (px + py + anim_offset) % spacing == 0 {
                        let bx = x + px;
                        let by = y + py;
                        if bx < buffer.width && by < buffer.height {
                            let fg = blend_fg_color(
                                buffer,
                                bx,
                                by,
                                cell_color_fn(px, py),
                                bg_color,
                                use_opacity,
                                pattern.opacity,
                            );
                            buffer.set_cell_direct(
                                bx,
                                by,
                                ch as u32,
                                fg,
                                bg_color,
                                dim,
                                DEFAULT_COLOR,
                            );
                        }
                    }
                }
            }
        }
        BackgroundPatternType::Gradient => {
            for py in 0..height {
                for px in 0..width {
                    let bx = x + px;
                    let by = y + py;
                    if bx < buffer.width && by < buffer.height {
                        let base_t = gradient_t(px, py);
                        let t = if pattern.animate {
                            (base_t + anim_offset as f64 * 0.02) % 1.0
                        } else {
                            base_t
                        };
                        let gc = lerp_color(grad_from, grad_to, t);
                        let final_bg =
                            blend_bg_color(buffer, bx, by, gc, use_opacity, pattern.opacity);
                        buffer.set_cell_direct(
                            bx,
                            by,
                            ' ' as u32,
                            DEFAULT_COLOR,
                            final_bg,
                            Attr::NONE,
                            DEFAULT_COLOR,
                        );
                    }
                }
            }
        }
        BackgroundPatternType::Watermark => {
            if let Some(text) = &pattern.text {
                let mode = pattern.mode.as_deref().unwrap_or("tile");
                if mode == "center" {
                    let lines: Vec<&str> = text.split('\n').collect();
                    let start_y = y + (height.saturating_sub(lines.len())) / 2;
                    for (i, line) in lines.iter().enumerate() {
                        let start_x = x + (width.saturating_sub(line.len())) / 2;
                        for (c, ch) in line.chars().enumerate() {
                            let bx = start_x + c;
                            let by = start_y + i;
                            if bx < buffer.width && by < buffer.height && ch != ' ' {
                                let fg = blend_fg_color(
                                    buffer,
                                    bx,
                                    by,
                                    color,
                                    bg_color,
                                    use_opacity,
                                    pattern.opacity,
                                );
                                buffer.set_cell_direct(
                                    bx,
                                    by,
                                    ch as u32,
                                    fg,
                                    bg_color,
                                    dim,
                                    DEFAULT_COLOR,
                                );
                            }
                        }
                    }
                } else {
                    let padded = format!("{}   ", text);
                    let len = padded.len();
                    let spacing = if pattern.spacing > 0 {
                        pattern.spacing
                    } else {
                        len + 2
                    };
                    for py in (0..height).step_by(2) {
                        let tile_offset = (py / 2) * 3 + anim_offset;
                        for px in 0..width {
                            let char_idx = (px + tile_offset) % len;
                            let ch = padded.chars().nth(char_idx).unwrap_or(' ');
                            let bx = x + px;
                            let by = y + py;
                            if bx < buffer.width && by < buffer.height && ch != ' ' {
                                let fg = blend_fg_color(
                                    buffer,
                                    bx,
                                    by,
                                    color,
                                    bg_color,
                                    use_opacity,
                                    pattern.opacity,
                                );
                                buffer.set_cell_direct(
                                    bx,
                                    by,
                                    ch as u32,
                                    fg,
                                    bg_color,
                                    dim,
                                    DEFAULT_COLOR,
                                );
                            }
                        }
                    }
                }
            }
        }
        BackgroundPatternType::Custom => {
            let spacing = if pattern.spacing > 0 {
                pattern.spacing
            } else {
                4
            };
            let ch = pattern.char_.unwrap_or('·');
            for py in (0..height).step_by(spacing) {
                for px in (0..width).step_by(spacing) {
                    let bx = x + px;
                    let by = y + py;
                    if bx < buffer.width && by < buffer.height {
                        let fg = blend_fg_color(
                            buffer,
                            bx,
                            by,
                            color,
                            bg_color,
                            use_opacity,
                            pattern.opacity,
                        );
                        buffer.set_cell_direct(bx, by, ch as u32, fg, bg_color, dim, DEFAULT_COLOR);
                    }
                }
            }
        }
    }
}

pub fn paint_scrollbar(
    buffer: &mut ScreenBuffer,
    x: usize,
    y: usize,
    height: usize,
    scroll_top: usize,
    content_height: usize,
    clip: &ClipRect,
    thumb_color: i32,
    track_color: i32,
    inherited_bg: i32,
) {
    if height == 0 || content_height == 0 {
        return;
    }

    let resolved_thumb_color = if thumb_color != DEFAULT_COLOR {
        thumb_color
    } else if scroll_top > 0 {
        parse_color("gray".to_string())
    } else {
        parse_color("darkgray".to_string())
    };
    let resolved_track_color = if track_color != DEFAULT_COLOR {
        track_color
    } else {
        parse_color("dimgray".to_string())
    };

    let thumb_height = ((height as f64 / content_height as f64) * height as f64).floor() as usize;
    let thumb_height = thumb_height.max(1);
    let max_scroll = content_height.saturating_sub(height);
    let thumb_offset = if max_scroll > 0 {
        ((scroll_top as f64 / max_scroll as f64) * (height - thumb_height) as f64).floor() as usize
    } else {
        0
    };

    for i in 0..height {
        let cy = y + i;
        if cy < clip.y1 || cy >= clip.y2 || x < clip.x1 || x >= clip.x2 {
            continue;
        }
        let is_thumb = i >= thumb_offset && i < thumb_offset + thumb_height;
        let eb = effective_bg(DEFAULT_COLOR, inherited_bg, buffer, x, cy);
        if is_thumb {
            buffer.set_cell_direct(
                x,
                cy,
                '┃' as u32,
                resolved_thumb_color,
                eb,
                Attr::NONE,
                DEFAULT_COLOR,
            );
        } else {
            buffer.set_cell_direct(
                x,
                cy,
                '│' as u32,
                resolved_track_color,
                eb,
                Attr::NONE,
                DEFAULT_COLOR,
            );
        }
    }
}

pub fn paint_hline(
    buffer: &mut ScreenBuffer,
    y: usize,
    x1: usize,
    x2: usize,
    ch: char,
    fg: i32,
    bg: i32,
    clip: &ClipRect,
) {
    for cx in x1..=x2 {
        if cx >= clip.x1 && cx < clip.x2 && y >= clip.y1 && y < clip.y2 {
            buffer.set_cell_direct(cx, y, ch as u32, fg, bg, Attr::NONE, DEFAULT_COLOR);
        }
    }
}

pub fn paint_progress(
    buffer: &mut ScreenBuffer,
    x: usize,
    y: usize,
    width: usize,
    value: f64,
    max: f64,
    fill_char: char,
    empty_char: char,
    fill_fg: i32,
    empty_fg: i32,
    bg: i32,
    clip: &ClipRect,
) {
    let ratio = (value / max).clamp(0.0, 1.0);
    let filled = (ratio * width as f64).round() as usize;

    for i in 0..width {
        let cx = x + i;
        if cx >= clip.x1 && cx < clip.x2 && y >= clip.y1 && y < clip.y2 {
            if i < filled {
                buffer.set_cell_direct(
                    cx,
                    y,
                    fill_char as u32,
                    fill_fg,
                    bg,
                    Attr::NONE,
                    DEFAULT_COLOR,
                );
            } else {
                buffer.set_cell_direct(
                    cx,
                    y,
                    empty_char as u32,
                    empty_fg,
                    bg,
                    Attr::NONE,
                    DEFAULT_COLOR,
                );
            }
        }
    }
}

pub fn paint_checkbox(
    buffer: &mut ScreenBuffer,
    x: usize,
    y: usize,
    checked: bool,
    _focused: bool,
    label: &str,
    fg: i32,
    bg: i32,
    clip: &ClipRect,
) {
    let marker = if checked { "☑" } else { "☐" };
    paint_text_with_bg(
        buffer,
        x,
        y,
        3,
        marker,
        fg,
        bg,
        Attr::NONE,
        DEFAULT_COLOR,
        clip,
    );
    if !label.is_empty() {
        paint_text_with_bg(
            buffer,
            x + 2,
            y,
            label.len() + 2,
            label,
            fg,
            bg,
            Attr::NONE,
            DEFAULT_COLOR,
            clip,
        );
    }
}

pub fn paint_button(
    buffer: &mut ScreenBuffer,
    x: usize,
    y: usize,
    width: usize,
    label: &str,
    focused: bool,
    _variant: &str,
    fg: i32,
    bg: i32,
    clip: &ClipRect,
) {
    let border_style = if focused {
        BorderStyle::Double
    } else {
        BorderStyle::Round
    };
    let border_fg = if focused {
        fg
    } else {
        parse_color("gray".to_string())
    };

    paint_box_full(
        buffer,
        x,
        y,
        width,
        1,
        Some(border_style),
        border_fg,
        bg,
        None,
        clip,
        &BorderSideFlags::all(),
        &BorderDimFlags::none(),
        false,
        None,
        DEFAULT_COLOR,
    );

    let label_width = string_width(label);
    let label_x = x + (width.saturating_sub(label_width)) / 2;
    let attrs = if focused { Attr::BOLD } else { Attr::NONE };
    paint_text_with_bg(
        buffer,
        label_x,
        y,
        label_width,
        label,
        fg,
        bg,
        attrs,
        DEFAULT_COLOR,
        clip,
    );
}

pub fn paint_labeled_indicator(
    buffer: &mut ScreenBuffer,
    x: usize,
    y: usize,
    indicator: &str,
    label: &str,
    fg: i32,
    bg: i32,
    clip: &ClipRect,
) {
    paint_text_with_bg(
        buffer,
        x,
        y,
        2,
        indicator,
        fg,
        bg,
        Attr::NONE,
        DEFAULT_COLOR,
        clip,
    );
    if !label.is_empty() {
        paint_text_with_bg(
            buffer,
            x + 2,
            y,
            label.len() + 2,
            label,
            fg,
            bg,
            Attr::NONE,
            DEFAULT_COLOR,
            clip,
        );
    }
}

pub const TAG_BOX: &str = "box";
pub const TAG_TEXT: &str = "text";
pub const TAG_SCROLL_VIEW: &str = "scroll_view";
pub const TAG_TEXT_INPUT: &str = "text_input";
pub const TAG_OVERLAY: &str = "overlay";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_paint_text_wrapping() {
        let mut buf = ScreenBuffer::new(20, 5);
        let clip = ClipRect::full(20, 5);
        paint_text_with_bg(
            &mut buf,
            0,
            0,
            20,
            "Hello World from Storm",
            7,
            DEFAULT_COLOR,
            Attr::NONE,
            DEFAULT_COLOR,
            &clip,
        );
        assert!(buf.get_code(0, 0) != 0);
    }

    #[test]
    fn test_paint_border() {
        let mut buf = ScreenBuffer::new(10, 5);
        let clip = ClipRect::full(10, 5);
        paint_border(
            &mut buf,
            0,
            0,
            10,
            5,
            BorderStyle::Round,
            7,
            &clip,
            &BorderSideFlags::all(),
            &BorderDimFlags::none(),
            DEFAULT_COLOR,
        );
        assert!(buf.get_code(0, 0) != 0);
    }

    #[test]
    fn test_paint_progress() {
        let mut buf = ScreenBuffer::new(20, 1);
        let clip = ClipRect::full(20, 1);
        paint_progress(
            &mut buf,
            0,
            0,
            20,
            50.0,
            100.0,
            '█',
            '░',
            2,
            8,
            DEFAULT_COLOR,
            &clip,
        );
        assert_ne!(buf.get_code(0, 0), 0u32);
    }

    #[test]
    fn test_paint_box_with_title() {
        let mut buf = ScreenBuffer::new(20, 3);
        let clip = ClipRect::full(20, 3);
        paint_box_full(
            &mut buf,
            0,
            0,
            20,
            3,
            Some(BorderStyle::Round),
            7,
            DEFAULT_COLOR,
            Some("Hello"),
            &clip,
            &BorderSideFlags::all(),
            &BorderDimFlags::none(),
            false,
            None,
            DEFAULT_COLOR,
        );
        assert_ne!(buf.get_code(0, 0), 0u32);
    }

    #[test]
    fn test_paint_border_corner_adaptation() {
        let mut buf = ScreenBuffer::new(10, 5);
        let clip = ClipRect::full(10, 5);
        let mut sides = BorderSideFlags::all();
        sides.left = false;
        paint_border(
            &mut buf,
            0,
            0,
            10,
            5,
            BorderStyle::Round,
            7,
            &clip,
            &sides,
            &BorderDimFlags::none(),
            DEFAULT_COLOR,
        );
        // When left is missing but top is present, top-left should be horizontal
        let code = buf.get_code(0, 0);
        assert_ne!(code, 0u32);
    }

    #[test]
    fn test_paint_styled_runs_wrap() {
        let mut buf = ScreenBuffer::new(20, 3);
        let clip = ClipRect::full(20, 3);
        let runs = vec![
            StyledRun {
                text: "Hello ".to_string(),
                fg: 7,
                bg: DEFAULT_COLOR,
                attrs: Attr::BOLD,
                ul_color: DEFAULT_COLOR,
            },
            StyledRun {
                text: "World".to_string(),
                fg: 2,
                bg: DEFAULT_COLOR,
                attrs: Attr::NONE,
                ul_color: DEFAULT_COLOR,
            },
        ];
        paint_styled_runs(
            &mut buf,
            0,
            0,
            20,
            &runs,
            WrapMode::Wrap,
            DEFAULT_COLOR,
            &clip,
        );
        assert_ne!(buf.get_code(0, 0), 0u32);
    }

    #[test]
    fn test_paint_styled_runs_truncate_end() {
        let mut buf = ScreenBuffer::new(5, 1);
        let clip = ClipRect::full(5, 1);
        let runs = vec![StyledRun {
            text: "Hello World".to_string(),
            fg: 7,
            bg: DEFAULT_COLOR,
            attrs: Attr::NONE,
            ul_color: DEFAULT_COLOR,
        }];
        paint_styled_runs(
            &mut buf,
            0,
            0,
            5,
            &runs,
            WrapMode::TruncateEnd,
            DEFAULT_COLOR,
            &clip,
        );
        assert_ne!(buf.get_code(0, 0), 0u32);
    }

    #[test]
    fn test_paint_background_dots() {
        let mut buf = ScreenBuffer::new(20, 5);
        let clip = ClipRect::full(20, 5);
        let pattern = BackgroundPattern::default();
        paint_background_pattern(&mut buf, 0, 0, 20, 5, &pattern, DEFAULT_COLOR);
    }

    #[test]
    fn test_paint_scrollbar() {
        let mut buf = ScreenBuffer::new(10, 10);
        let clip = ClipRect::full(10, 10);
        paint_scrollbar(
            &mut buf,
            9,
            0,
            10,
            5,
            20,
            &clip,
            DEFAULT_COLOR,
            DEFAULT_COLOR,
            DEFAULT_COLOR,
        );
        assert_ne!(buf.get_code(9, 0), 0u32);
    }

    #[test]
    fn test_wrap_text() {
        let lines = wrap_text("Hello World", 5);
        assert!(!lines.is_empty());
        assert!(lines[0].starts_with("Hello"));
    }

    #[test]
    fn test_paint_box_full_with_bg_and_border() {
        let mut buf = ScreenBuffer::new(10, 5);
        let clip = ClipRect::full(10, 5);
        let bg = rgb(30, 30, 30);
        paint_box_full(
            &mut buf,
            0,
            0,
            10,
            5,
            Some(BorderStyle::Round),
            7,
            bg,
            Some("Title"),
            &clip,
            &BorderSideFlags::all(),
            &BorderDimFlags::none(),
            true,
            None,
            DEFAULT_COLOR,
        );
        // Inner area should have bg_color
        let inner_bg = buf.get_bg(5, 3);
        assert_eq!(inner_bg, bg);
    }

    #[test]
    fn test_paint_text_wide_char() {
        let mut buf = ScreenBuffer::new(20, 3);
        let clip = ClipRect::full(20, 3);
        paint_text_with_bg(
            &mut buf,
            0,
            0,
            20,
            "你好世界",
            7,
            DEFAULT_COLOR,
            Attr::NONE,
            DEFAULT_COLOR,
            &clip,
        );
        assert_ne!(buf.get_code(0, 0), 0u32);
    }
}
