use std::collections::HashMap;

use crate::core::buffer::ScreenBuffer;
use crate::core::diff::LinkRange;
use crate::core::types::{parse_color, Attr, BorderStyle, DEFAULT_COLOR};
use crate::core::unicode::string_width;
use crate::reconciler::renderer::*;
use crate::reconciler::types::RenderNode;

#[derive(Debug, Clone)]
pub struct PaintResult {
    pub buffer: ScreenBuffer,
    pub cursor_x: i32,
    pub cursor_y: i32,
}

pub fn paint_tree(
    root: &RenderNode,
    width: usize,
    height: usize,
    root_bg: Option<&str>,
) -> PaintResult {
    let mut buffer = ScreenBuffer::new(width, height);
    let mut ctx = TreeRenderCtx::new(width, height, root_bg);

    if let Some(bg) = root_bg {
        let bg_color = parse_color(bg.to_string());
        buffer.fill(
            0,
            0,
            width,
            height,
            ' ',
            DEFAULT_COLOR,
            bg_color,
            Attr::NONE,
            DEFAULT_COLOR,
        );
    }

    let clip = ClipRect::full(width, height);
    let mut overlays: Vec<&RenderNode> = Vec::new();

    for child in &root.children {
        if child.tag == TAG_OVERLAY {
            overlays.push(child);
        } else {
            collect_overlays_from_tree(child, &mut overlays);
            paint_element(
                &mut buffer,
                child,
                &clip,
                0,
                0,
                &mut ctx,
                false,
                DEFAULT_COLOR,
            );
        }
    }

    overlays.sort_by(|a, b| {
        let za = a.props.get("zIndex").and_then(|v| v.as_i64()).unwrap_or(0);
        let zb = b.props.get("zIndex").and_then(|v| v.as_i64()).unwrap_or(0);
        za.cmp(&zb)
    });

    for overlay in overlays {
        paint_overlay_element(&mut buffer, overlay, &clip, width, height, &mut ctx);
    }

    PaintResult {
        buffer,
        cursor_x: ctx.cursor_x,
        cursor_y: ctx.cursor_y,
    }
}

struct TreeRenderCtx {
    cursor_x: i32,
    cursor_y: i32,
    links: Vec<LinkRange>,
}

impl TreeRenderCtx {
    fn new(_width: usize, _height: usize, _root_bg: Option<&str>) -> Self {
        Self {
            cursor_x: -1,
            cursor_y: -1,
            links: Vec::new(),
        }
    }
}

fn collect_overlays_from_tree<'a>(element: &'a RenderNode, overlays: &mut Vec<&'a RenderNode>) {
    for child in &element.children {
        if child.tag == TAG_OVERLAY {
            overlays.push(child);
        } else {
            collect_overlays_from_tree(child, overlays);
        }
    }
}

fn prop_str(element: &RenderNode, key: &str) -> Option<String> {
    element
        .props
        .get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

fn prop_i32(element: &RenderNode, key: &str) -> Option<i32> {
    element
        .props
        .get(key)
        .and_then(|v| v.as_i64())
        .map(|v| v as i32)
}

fn prop_u32(element: &RenderNode, key: &str) -> Option<u32> {
    element
        .props
        .get(key)
        .and_then(|v| v.as_u64())
        .map(|v| v as u32)
}

fn prop_bool(element: &RenderNode, key: &str) -> Option<bool> {
    element.props.get(key).and_then(|v| v.as_bool())
}

fn prop_color(element: &RenderNode, key: &str) -> i32 {
    match element.props.get(key) {
        Some(v) if v.is_string() => parse_color(v.as_str().unwrap().to_string()),
        Some(v) if v.is_number() => v.as_i64().unwrap() as i32,
        _ => DEFAULT_COLOR,
    }
}

fn collect_text(element: &RenderNode) -> String {
    let mut text = String::new();
    if element.tag == "#text" {
        if let Some(t) = element.props.get("text").and_then(|v| v.as_str()) {
            text.push_str(t);
        }
    }
    for child in &element.children {
        text.push_str(&collect_text(child));
    }
    text
}

fn collect_styled_runs_from_element(
    element: &RenderNode,
    inherited: &HashMap<String, serde_json::Value>,
) -> Vec<StyledRun> {
    let mut runs = Vec::new();
    let mut merged = inherited.clone();
    for key in &[
        "color",
        "bgColor",
        "backgroundColor",
        "bold",
        "dim",
        "dimColor",
        "italic",
        "underline",
        "strikethrough",
        "inverse",
        "underlineColor",
    ] {
        if let Some(val) = element.props.get(*key) {
            merged.insert(key.to_string(), val.clone());
        }
    }

    if element.tag == "#text" {
        let text = element
            .props
            .get("text")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let fg = merged
            .get("color")
            .map(|v| json_to_color(v))
            .unwrap_or(DEFAULT_COLOR);
        let bg = merged
            .get("bgColor")
            .or_else(|| merged.get("backgroundColor"))
            .map(|v| json_to_color(v))
            .unwrap_or(DEFAULT_COLOR);
        let mut attrs = Attr::NONE;
        if merged
            .get("bold")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            attrs |= Attr::BOLD;
        }
        if merged
            .get("dim")
            .or_else(|| merged.get("dimColor"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            attrs |= Attr::DIM;
        }
        if merged
            .get("italic")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            attrs |= Attr::ITALIC;
        }
        if merged
            .get("underline")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            attrs |= Attr::UNDERLINE;
        }
        if merged
            .get("strikethrough")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            attrs |= Attr::STRIKETHROUGH;
        }
        if merged
            .get("inverse")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            attrs |= Attr::INVERSE;
        }
        let ul_color = merged
            .get("underlineColor")
            .map(|v| json_to_color(v))
            .unwrap_or(DEFAULT_COLOR);
        runs.push(StyledRun {
            text: text.to_string(),
            fg,
            bg,
            attrs,
            ul_color,
        });
    } else {
        for child in &element.children {
            runs.extend(collect_styled_runs_from_element(child, &merged));
        }
    }
    runs
}

fn json_to_color(v: &serde_json::Value) -> i32 {
    if v.is_string() {
        parse_color(v.as_str().unwrap().to_string())
    } else if v.is_number() {
        v.as_i64().unwrap() as i32
    } else {
        DEFAULT_COLOR
    }
}

fn paint_element(
    buffer: &mut ScreenBuffer,
    element: &RenderNode,
    clip: &ClipRect,
    scroll_offset_x: i32,
    scroll_offset_y: i32,
    ctx: &mut TreeRenderCtx,
    _sticky_from_parent: bool,
    inherited_bg: i32,
) {
    let layout = match &element.layout {
        Some(l) => l,
        None => return,
    };

    let x = (layout.x as i32 - scroll_offset_x).max(0) as usize;
    let y = (layout.y as i32 - scroll_offset_y).max(0) as usize;
    let lw = layout.width as usize;
    let lh = layout.height as usize;

    if element.tag != TAG_SCROLL_VIEW && element.tag != TAG_OVERLAY {
        let elem_right = x + lw;
        let elem_bottom = y + lh;
        if elem_right <= clip.x1 || x >= clip.x2 || elem_bottom <= clip.y1 || y >= clip.y2 {
            return;
        }
    }

    match element.tag.as_str() {
        TAG_BOX => paint_box_element(
            buffer,
            element,
            x,
            y,
            lw,
            lh,
            clip,
            scroll_offset_x,
            scroll_offset_y,
            ctx,
            inherited_bg,
        ),
        TAG_TEXT => paint_text_element(buffer, element, x, y, lw, clip, ctx, inherited_bg),
        TAG_SCROLL_VIEW => paint_scroll_view_element(
            buffer,
            element,
            x,
            y,
            lw,
            lh,
            clip,
            scroll_offset_x,
            scroll_offset_y,
            ctx,
            inherited_bg,
        ),
        TAG_TEXT_INPUT => {
            paint_text_input_element(buffer, element, x, y, lw, lh, clip, ctx, inherited_bg)
        }
        TAG_OVERLAY => {}
        _ => {
            for child in &element.children {
                paint_element(
                    buffer,
                    child,
                    clip,
                    scroll_offset_x,
                    scroll_offset_y,
                    ctx,
                    false,
                    inherited_bg,
                );
            }
        }
    }
}

fn paint_box_element(
    buffer: &mut ScreenBuffer,
    element: &RenderNode,
    x: usize,
    y: usize,
    lw: usize,
    lh: usize,
    clip: &ClipRect,
    scroll_offset_x: i32,
    scroll_offset_y: i32,
    ctx: &mut TreeRenderCtx,
    inherited_bg: i32,
) {
    let border_style = prop_str(element, "borderStyle").and_then(|s| match s.as_str() {
        "single" => Some(BorderStyle::Single),
        "double" => Some(BorderStyle::Double),
        "heavy" => Some(BorderStyle::Heavy),
        "round" => Some(BorderStyle::Round),
        "none" => Some(BorderStyle::None),
        _ => Some(BorderStyle::Round),
    });
    let border_color = prop_color(element, "borderColor");
    let bg_color = prop_color(element, "backgroundColor");
    let opaque = prop_bool(element, "opaque").unwrap_or(false);
    let title = prop_str(element, "title");

    let mut sides = BorderSideFlags::all();
    if let Some(bs) = &border_style {
        if *bs != BorderStyle::None {
            sides.top = prop_bool(element, "borderTop").unwrap_or(true);
            sides.bottom = prop_bool(element, "borderBottom").unwrap_or(true);
            sides.left = prop_bool(element, "borderLeft").unwrap_or(true);
            sides.right = prop_bool(element, "borderRight").unwrap_or(true);
        }
    }

    let mut dim_flags = BorderDimFlags::none();
    if prop_bool(element, "borderDimColor").unwrap_or(false) {
        dim_flags.all = true;
    }
    if prop_bool(element, "borderTopDimColor").unwrap_or(false) {
        dim_flags.top = true;
    }
    if prop_bool(element, "borderBottomDimColor").unwrap_or(false) {
        dim_flags.bottom = true;
    }
    if prop_bool(element, "borderLeftDimColor").unwrap_or(false) {
        dim_flags.left = true;
    }
    if prop_bool(element, "borderRightDimColor").unwrap_or(false) {
        dim_flags.right = true;
    }

    let bg_pattern = element
        .props
        .get("background")
        .map(|_| BackgroundPattern::default());
    let effective_bg = if bg_color != DEFAULT_COLOR {
        bg_color
    } else {
        inherited_bg
    };

    paint_box_full(
        buffer,
        x,
        y,
        lw,
        lh,
        border_style,
        border_color,
        bg_color,
        title.as_deref(),
        clip,
        &sides,
        &dim_flags,
        opaque,
        bg_pattern.as_ref(),
        effective_bg,
    );

    let has_border = border_style.is_some() && border_style != Some(BorderStyle::None);
    let overflow_hidden = prop_str(element, "overflow")
        .map(|s| s == "hidden")
        .unwrap_or(false);
    let overflow_x_hidden = prop_str(element, "overflowX")
        .map(|s| s == "hidden")
        .unwrap_or(false);
    let overflow_y_hidden = prop_str(element, "overflowY")
        .map(|s| s == "hidden")
        .unwrap_or(false);

    let clip_x = has_border || overflow_hidden || overflow_x_hidden;
    let clip_y = has_border || overflow_hidden || overflow_y_hidden;

    let mut child_clip = *clip;
    if clip_x || clip_y {
        let border_offset = if has_border { 1 } else { 0 };
        child_clip = intersect_clip(
            clip,
            &ClipRect {
                x1: if clip_x { x + border_offset } else { clip.x1 },
                y1: if clip_y { y + border_offset } else { clip.y1 },
                x2: if clip_x {
                    x + lw - border_offset
                } else {
                    clip.x2
                },
                y2: if clip_y {
                    y + lh - border_offset
                } else {
                    clip.y2
                },
            },
        );
    }

    let _sticky_children = prop_bool(element, "stickyChildren").unwrap_or(false);

    for child in &element.children {
        paint_element(
            buffer,
            child,
            &child_clip,
            scroll_offset_x,
            scroll_offset_y,
            ctx,
            false,
            effective_bg,
        );
    }
}

fn paint_text_element(
    buffer: &mut ScreenBuffer,
    element: &RenderNode,
    x: usize,
    y: usize,
    lw: usize,
    clip: &ClipRect,
    _ctx: &mut TreeRenderCtx,
    inherited_bg: i32,
) {
    let runs = collect_styled_runs_from_element(element, &HashMap::new());
    if runs.is_empty() {
        return;
    }

    let wrap_mode = match prop_str(element, "wrap").as_deref() {
        Some("truncate-start") => WrapMode::TruncateStart,
        Some("truncate-middle") => WrapMode::TruncateMiddle,
        Some("truncate-end") | Some("truncate") => WrapMode::TruncateEnd,
        _ => WrapMode::Wrap,
    };

    paint_styled_runs(buffer, x, y, lw, &runs, wrap_mode, inherited_bg, clip);
}

fn paint_scroll_view_element(
    buffer: &mut ScreenBuffer,
    element: &RenderNode,
    x: usize,
    y: usize,
    lw: usize,
    lh: usize,
    clip: &ClipRect,
    scroll_offset_x: i32,
    scroll_offset_y: i32,
    ctx: &mut TreeRenderCtx,
    inherited_bg: i32,
) {
    let border_style = prop_str(element, "borderStyle").and_then(|s| match s.as_str() {
        "single" => Some(BorderStyle::Single),
        "double" => Some(BorderStyle::Double),
        "heavy" => Some(BorderStyle::Heavy),
        "round" => Some(BorderStyle::Round),
        _ => Some(BorderStyle::Round),
    });
    let bg_color = prop_color(element, "backgroundColor");
    let effective_bg = if bg_color != DEFAULT_COLOR {
        bg_color
    } else {
        inherited_bg
    };

    if let Some(bs) = &border_style {
        let border_color = prop_color(element, "borderColor");
        paint_border(
            buffer,
            x,
            y,
            lw,
            lh,
            *bs,
            border_color,
            clip,
            &BorderSideFlags::all(),
            &BorderDimFlags::none(),
            effective_bg,
        );
    }

    if bg_color != DEFAULT_COLOR {
        let border_offset = if border_style.is_some() { 1 } else { 0 };
        buffer.fill(
            (x + border_offset) as isize,
            (y + border_offset) as isize,
            lw.saturating_sub(2 * border_offset),
            lh.saturating_sub(2 * border_offset),
            ' ',
            DEFAULT_COLOR,
            bg_color,
            Attr::NONE,
            DEFAULT_COLOR,
        );
    }

    let border_offset = if border_style.is_some() { 1 } else { 0 };
    let viewport_x = x + border_offset;
    let viewport_y = y + border_offset;
    let viewport_w = lw.saturating_sub(2 * border_offset);
    let viewport_h = lh.saturating_sub(2 * border_offset);

    if viewport_w == 0 || viewport_h == 0 {
        return;
    }

    let content_height = viewport_h + 50;
    let max_scroll = content_height.saturating_sub(viewport_h) as i32;
    let scroll_top = prop_i32(element, "scrollTop")
        .unwrap_or(0)
        .clamp(0, max_scroll) as usize;

    let will_have_vbar = content_height > viewport_h && viewport_h > 0;
    let scrollbar_reserve = if will_have_vbar { 1 } else { 0 };

    let viewport_clip = intersect_clip(
        clip,
        &ClipRect {
            x1: viewport_x,
            y1: viewport_y,
            x2: viewport_x + viewport_w - scrollbar_reserve,
            y2: viewport_y + viewport_h,
        },
    );

    if viewport_clip.is_empty() {
        return;
    }

    let scroll_offset_y_new = scroll_offset_y + scroll_top as i32;

    for child in &element.children {
        paint_element(
            buffer,
            child,
            &viewport_clip,
            scroll_offset_x,
            scroll_offset_y_new,
            ctx,
            false,
            effective_bg,
        );
    }

    if will_have_vbar {
        let sb_x = viewport_x + viewport_w - 1;
        let thumb_fg = prop_color(element, "scrollbarThumbColor");
        let track_fg = prop_color(element, "scrollbarTrackColor");
        paint_scrollbar(
            buffer,
            sb_x,
            viewport_y,
            viewport_h,
            scroll_top,
            max_scroll as usize,
            clip,
            thumb_fg,
            track_fg,
            effective_bg,
        );
    }
}

fn paint_text_input_element(
    buffer: &mut ScreenBuffer,
    element: &RenderNode,
    x: usize,
    y: usize,
    lw: usize,
    _lh: usize,
    clip: &ClipRect,
    ctx: &mut TreeRenderCtx,
    inherited_bg: i32,
) {
    let value = prop_str(element, "value").unwrap_or_default();
    let placeholder = prop_str(element, "placeholder").unwrap_or_default();
    let focused = prop_bool(element, "focused").unwrap_or(false);
    let cursor_offset = prop_u32(element, "cursorOffset").unwrap_or(0) as usize;
    let show_cursor = prop_bool(element, "showCursor").unwrap_or(true);

    let border_style = BorderStyle::Round;
    let border_color = if focused {
        parse_color("cyan".to_string())
    } else {
        parse_color("gray".to_string())
    };
    let bg_color = prop_color(element, "backgroundColor");
    let effective_bg = if bg_color != DEFAULT_COLOR {
        bg_color
    } else {
        inherited_bg
    };

    paint_box_full(
        buffer,
        x,
        y,
        lw,
        1,
        Some(border_style),
        border_color,
        bg_color,
        None,
        clip,
        &BorderSideFlags::all(),
        &BorderDimFlags::none(),
        false,
        None,
        effective_bg,
    );

    let display_text = if value.is_empty() {
        placeholder.clone()
    } else {
        value.clone()
    };
    let inner_x = x + 1;
    let inner_w = lw.saturating_sub(2);
    let inner_clip = intersect_clip(
        clip,
        &ClipRect {
            x1: inner_x,
            y1: y,
            x2: inner_x + inner_w,
            y2: y + 1,
        },
    );

    let text_fg = if value.is_empty() {
        parse_color("gray".to_string())
    } else {
        DEFAULT_COLOR
    };
    let text_attrs = if value.is_empty() {
        Attr::DIM
    } else {
        Attr::NONE
    };

    paint_text_with_bg(
        buffer,
        inner_x,
        y,
        inner_w,
        &display_text,
        text_fg,
        effective_bg,
        text_attrs,
        effective_bg,
        &inner_clip,
    );

    if focused && show_cursor && cursor_offset < inner_w {
        let cursor_x = inner_x + cursor_offset;
        if cursor_x < clip.x2 && y >= clip.y1 && y < clip.y2 {
            let ch = display_text.chars().nth(cursor_offset).unwrap_or(' ');
            buffer.set_cell_direct(
                cursor_x,
                y,
                ch as u32,
                DEFAULT_COLOR,
                effective_bg,
                Attr::INVERSE,
                DEFAULT_COLOR,
            );
            ctx.cursor_x = cursor_x as i32;
            ctx.cursor_y = y as i32;
        }
    }
}

fn paint_overlay_element(
    buffer: &mut ScreenBuffer,
    element: &RenderNode,
    clip: &ClipRect,
    screen_width: usize,
    screen_height: usize,
    ctx: &mut TreeRenderCtx,
) {
    let position = prop_str(element, "position").unwrap_or_else(|| "center".to_string());

    let overlay_width = match element.props.get("width") {
        Some(v) if v.is_string() => {
            let s = v.as_str().unwrap();
            if s.ends_with('%') {
                (s.trim_end_matches('%').parse::<f64>().unwrap_or(60.0) / 100.0
                    * screen_width as f64)
                    .floor() as usize
            } else {
                s.parse::<usize>().unwrap_or(60.min(screen_width))
            }
        }
        Some(v) if v.is_number() => (v.as_u64().unwrap_or(60) as usize).min(screen_width),
        _ => 60.min(screen_width),
    };

    let overlay_height = match element.props.get("height") {
        Some(v) if v.is_number() => (v.as_u64().unwrap_or(20) as usize).min(screen_height),
        _ => 20.min(screen_height),
    };

    let (overlay_x, overlay_y) = match position.as_str() {
        "top" => ((screen_width - overlay_width) / 2, 0),
        "bottom" => (
            (screen_width - overlay_width) / 2,
            screen_height - overlay_height,
        ),
        _ => (
            (screen_width - overlay_width) / 2,
            (screen_height - overlay_height) / 2,
        ),
    };

    let border_style = prop_str(element, "borderStyle").and_then(|s| match s.as_str() {
        "single" => Some(BorderStyle::Single),
        "double" => Some(BorderStyle::Double),
        "heavy" => Some(BorderStyle::Heavy),
        "round" => Some(BorderStyle::Round),
        _ => Some(BorderStyle::Round),
    });
    let overlay_bg = prop_color(element, "backgroundColor");
    let border_color = prop_color(element, "borderColor");

    if let Some(bs) = border_style {
        if bs != BorderStyle::None {
            paint_border(
                buffer,
                overlay_x,
                overlay_y,
                overlay_width,
                overlay_height,
                bs,
                border_color,
                clip,
                &BorderSideFlags::all(),
                &BorderDimFlags::none(),
                overlay_bg,
            );
        }
    }

    let border_offset = if border_style.is_some() { 1 } else { 0 };
    if overlay_bg != DEFAULT_COLOR {
        buffer.fill(
            (overlay_x + border_offset) as isize,
            (overlay_y + border_offset) as isize,
            overlay_width.saturating_sub(2 * border_offset),
            overlay_height.saturating_sub(2 * border_offset),
            ' ',
            DEFAULT_COLOR,
            overlay_bg,
            Attr::NONE,
            DEFAULT_COLOR,
        );
    }

    let child_clip = intersect_clip(
        clip,
        &ClipRect {
            x1: overlay_x + border_offset,
            y1: overlay_y + border_offset,
            x2: overlay_x + overlay_width - border_offset,
            y2: overlay_y + overlay_height - border_offset,
        },
    );

    for child in &element.children {
        paint_element(buffer, child, &child_clip, 0, 0, ctx, false, overlay_bg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reconciler::types::RenderNode;

    #[test]
    fn test_paint_tree_empty() {
        let root = RenderNode::new("root");
        let result = paint_tree(&root, 80, 24, None);
        assert_eq!(result.buffer.width, 80);
        assert_eq!(result.buffer.height, 24);
    }

    #[test]
    fn test_paint_tree_with_box() {
        let mut root = RenderNode::new("root");
        let mut child = RenderNode::new("box");
        child
            .props
            .insert("borderStyle".to_string(), serde_json::json!("round"));
        child
            .props
            .insert("borderColor".to_string(), serde_json::json!("cyan"));
        child.layout = Some(crate::layout::LayoutResult {
            x: 0.0,
            y: 0.0,
            width: 20.0,
            height: 5.0,
            children: vec![],
        });
        root.children.push(child);
        let result = paint_tree(&root, 80, 24, None);
        assert_ne!(result.buffer.get_code(0, 0), 0);
    }

    #[test]
    fn test_paint_tree_with_text() {
        let mut root = RenderNode::new("root");
        let mut child = RenderNode::new("text");
        child
            .props
            .insert("text".to_string(), serde_json::json!("Hello"));
        child
            .props
            .insert("color".to_string(), serde_json::json!("white"));
        child.layout = Some(crate::layout::LayoutResult {
            x: 0.0,
            y: 0.0,
            width: 20.0,
            height: 1.0,
            children: vec![],
        });
        root.children.push(child);
        let result = paint_tree(&root, 80, 24, None);
        assert_ne!(result.buffer.get_code(0, 0), 0);
    }
}
