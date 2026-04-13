//! Paint trait and render_to_string pipeline.
//!
//! This is the core rendering bridge: components implement `Paint` to paint
//! their cells to a ScreenBuffer. The `render_to_string` function then
//! runs DiffRenderer to produce ANSI output — matching the TS architecture.

use crate::core::buffer::ScreenBuffer;
use crate::core::diff::{DiffRenderer, LinkRange};
use crate::core::render_context::RenderContext;
use crate::core::types::{parse_color, Attr, BorderStyle, DEFAULT_COLOR};
use crate::reconciler::renderer::{
    paint_background_pattern, paint_border, paint_box_full, paint_button, paint_checkbox,
    paint_hline, paint_progress, paint_scrollbar, paint_styled_runs, wrap_text, BackgroundPattern,
    BorderDimFlags, BorderSideFlags, ClipRect, StyledRun, WrapMode,
};

/// Trait for components that can paint themselves to a ScreenBuffer.
pub trait Paint {
    /// Paint this component into `buffer` at position (x, y) with given width.
    /// Height is determined by the component's natural size or the available space.
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect);

    /// Natural height of this component for the given width.
    fn natural_height(&self, width: usize) -> usize;
}

/// A layout item in the render tree.
#[derive(Debug, Clone)]
pub struct LayoutItem {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

/// Render a component tree to ANSI string output.
///
/// This is the Rust equivalent of TS `render()` → `paint()` → `DiffRenderer.render()` → `flush()`.
/// It creates a ScreenBuffer, paints all components, runs diff rendering, and returns ANSI output.
pub fn render_to_string<P: Paint>(components: &[&P], width: usize, height: usize) -> String {
    let mut buffer = ScreenBuffer::new(width, height);
    let clip = ClipRect::full(width, height);
    let mut y_offset = 0;

    for comp in components {
        let natural = comp.natural_height(width);
        let item_height = if natural > 0 { natural } else { 1 };
        if y_offset < height {
            comp.paint(&mut buffer, 0, y_offset, width, &clip);
            y_offset += item_height;
        }
    }

    let mut diff = DiffRenderer::new(width, height);
    let ctx = RenderContext::new(width, height);
    let links: Vec<LinkRange> = Vec::new();
    let result = diff.render(&buffer, &links, Some(&ctx));
    result.output
}

/// Paint a styled text run to buffer (matching TS collectStyledRuns + paintText).
pub fn paint_styled_text(
    buffer: &mut ScreenBuffer,
    x: usize,
    y: usize,
    width: usize,
    text: &str,
    fg: i32,
    bg: i32,
    attrs: u8,
    ul_color: i32,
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
        let cw = crate::core::unicode::char_width(ch) as usize;
        if cw == 0 {
            continue;
        }
        if cx + cw > x + width {
            cx = x;
            cy += 1;
        }
        if cy >= clip.y1 && cy < clip.y2 && cx >= clip.x1 && cx < clip.x2 {
            let effective_bg = if bg != DEFAULT_COLOR {
                bg
            } else {
                buffer.get_bg(cx, cy)
            };
            buffer.set_cell_direct(cx, cy, ch as u32, fg, effective_bg, attrs, ul_color);
            if cw == 2 && cx + 1 < clip.x2 {
                buffer.set_cell_direct(cx + 1, cy, 0, fg, effective_bg, attrs, ul_color);
            }
        }
        cx += cw;
    }
}

/// Paint a label with an indicator prefix (like "☑ label" or "◉ label").
pub fn paint_labeled_indicator(
    buffer: &mut ScreenBuffer,
    x: usize,
    y: usize,
    indicator: &str,
    label: &str,
    fg: i32,
    bg: i32,
    focused: bool,
    clip: &ClipRect,
) {
    let attrs = if focused { Attr::BOLD } else { Attr::NONE };
    let indicator_fg = if focused {
        parse_color(Some("cyan".to_string()))
    } else {
        fg
    };

    paint_styled_text(
        buffer,
        x,
        y,
        3,
        indicator,
        indicator_fg,
        bg,
        attrs,
        DEFAULT_COLOR,
        clip,
    );
    if !label.is_empty() {
        paint_styled_text(
            buffer,
            x + 3,
            y,
            label.len() + 1,
            label,
            fg,
            bg,
            Attr::NONE,
            DEFAULT_COLOR,
            clip,
        );
    }
}

/// Paint a bordered panel with title and content rows.
pub fn paint_panel(
    buffer: &mut ScreenBuffer,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    title: Option<&str>,
    border_style: BorderStyle,
    border_color: i32,
    bg_color: i32,
    clip: &ClipRect,
) {
    paint_box_full(
        buffer,
        x,
        y,
        width,
        height,
        Some(border_style),
        border_color,
        bg_color,
        title,
        clip,
        &BorderSideFlags::all(),
        &BorderDimFlags::none(),
        false,
        None,
        DEFAULT_COLOR,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::button::Button;
    use crate::components::checkbox::Checkbox;
    use crate::components::divider::Divider;
    use crate::components::text_component::TextComponent;

    #[test]
    fn test_render_to_string_empty() {
        let result = render_to_string::<TextComponent>(&[], 80, 24);
        assert!(result.is_empty() || result.contains("\x1b"));
    }

    #[test]
    fn test_render_to_string_with_text() {
        let text = TextComponent::new("Hello, Storm!");
        let result = render_to_string(&[&text], 80, 24);
        assert!(!result.is_empty());
    }

    #[test]
    fn test_paint_styled_text_basic() {
        let mut buf = ScreenBuffer::new(20, 3);
        let clip = ClipRect::full(20, 3);
        paint_styled_text(
            &mut buf,
            0,
            0,
            20,
            "Hello",
            7,
            DEFAULT_COLOR,
            Attr::BOLD,
            DEFAULT_COLOR,
            &clip,
        );
        assert_ne!(buf.get_code(0, 0), 0u32);
    }

    #[test]
    fn test_paint_labeled_indicator() {
        let mut buf = ScreenBuffer::new(20, 1);
        let clip = ClipRect::full(20, 1);
        paint_labeled_indicator(&mut buf, 0, 0, "☑", "Done", 7, DEFAULT_COLOR, false, &clip);
        assert_ne!(buf.get_code(0, 0), 0u32);
    }
}
