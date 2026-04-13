//! Box component - layout container primitive.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, BorderStyle, DEFAULT_COLOR};
use crate::layout::LayoutProps;
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{
    paint_box_full, paint_text_with_bg, BackgroundPattern, BorderDimFlags, BorderSideFlags,
    ClipRect,
};

#[derive(Debug, Clone, Default)]
pub struct BoxProps {
    pub layout: LayoutProps,
    pub border: bool,
    pub border_color: Option<String>,
    pub background_color: Option<String>,
    pub title: Option<String>,
    pub id: Option<String>,
    pub opaque: bool,
    pub border_sides: Option<BorderSideFlags>,
    pub border_dim_flags: Option<BorderDimFlags>,
    pub bg_pattern: Option<BackgroundPattern>,
    pub overflow: bool,
}

pub struct BoxComponent {
    pub props: BoxProps,
    pub children: Vec<BoxComponent>,
    pub text_children: Vec<String>,
}

impl BoxComponent {
    pub fn new() -> Self {
        Self {
            props: BoxProps::default(),
            children: Vec::new(),
            text_children: Vec::new(),
        }
    }

    pub fn with_props(mut self, props: BoxProps) -> Self {
        self.props = props;
        self
    }

    pub fn with_child(mut self, child: BoxComponent) -> Self {
        self.children.push(child);
        self
    }

    pub fn with_children(mut self, children: Vec<BoxComponent>) -> Self {
        self.children = children;
        self
    }

    pub fn with_text(mut self, text: &str) -> Self {
        self.text_children.push(text.to_string());
        self
    }

    pub fn with_title(mut self, title: &str) -> Self {
        self.props.title = Some(title.to_string());
        self
    }

    pub fn with_border(mut self, color: Option<&str>) -> Self {
        self.props.border = true;
        self.props.border_color = color.map(|s| s.to_string());
        self
    }

    pub fn with_background(mut self, color: &str) -> Self {
        self.props.background_color = Some(color.to_string());
        self
    }

    pub fn with_id(mut self, id: &str) -> Self {
        self.props.id = Some(id.to_string());
        self
    }

    pub fn with_flex_grow(mut self, grow: f32) -> Self {
        self.props.layout.flex_grow = grow;
        self
    }

    pub fn with_padding(mut self, padding: f32) -> Self {
        self.props.layout.padding_top = padding;
        self.props.layout.padding_right = padding;
        self.props.layout.padding_bottom = padding;
        self.props.layout.padding_left = padding;
        self
    }

    pub fn with_margin(mut self, margin: f32) -> Self {
        self.props.layout.margin_top = margin;
        self.props.layout.margin_right = margin;
        self.props.layout.margin_bottom = margin;
        self.props.layout.margin_left = margin;
        self
    }

    pub fn with_width(mut self, width: f32) -> Self {
        self.props.layout.width = Some(width);
        self
    }

    pub fn with_height(mut self, height: f32) -> Self {
        self.props.layout.height = Some(height);
        self
    }

    pub fn with_opaque(mut self, opaque: bool) -> Self {
        self.props.opaque = opaque;
        self
    }

    pub fn with_border_sides(mut self, sides: BorderSideFlags) -> Self {
        self.props.border_sides = Some(sides);
        self
    }

    pub fn with_border_dim_flags(mut self, dim_flags: BorderDimFlags) -> Self {
        self.props.border_dim_flags = Some(dim_flags);
        self
    }

    pub fn with_bg_pattern(mut self, pattern: BackgroundPattern) -> Self {
        self.props.bg_pattern = Some(pattern);
        self
    }

    pub fn with_overflow(mut self, overflow: bool) -> Self {
        self.props.overflow = overflow;
        self
    }

    pub fn child_count(&self) -> usize {
        self.children.len()
    }
}

impl Default for BoxComponent {
    fn default() -> Self {
        Self::new()
    }
}

impl Paint for BoxComponent {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let bg = self
            .props
            .background_color
            .as_ref()
            .map(|c| parse_color(c.clone()))
            .unwrap_or(DEFAULT_COLOR);
        let border_style = if self.props.border {
            BorderStyle::Round
        } else {
            BorderStyle::None
        };
        let border_color = self
            .props
            .border_color
            .as_ref()
            .map(|c| parse_color(c.clone()))
            .unwrap_or(DEFAULT_COLOR);
        let sides = self
            .props
            .border_sides
            .as_ref()
            .copied()
            .unwrap_or_else(BorderSideFlags::all);
        let dim_flags = self
            .props
            .border_dim_flags
            .as_ref()
            .copied()
            .unwrap_or_else(BorderDimFlags::none);

        let has_border = self.props.border;
        let inner_x = if has_border { x + 1 } else { x };
        let inner_y = if has_border { y + 1 } else { y };
        let inner_w = if has_border {
            width.saturating_sub(2)
        } else {
            width
        };
        let content_height = self.natural_height(width);

        paint_box_full(
            buffer,
            x,
            y,
            width,
            content_height,
            if has_border { Some(border_style) } else { None },
            border_color,
            bg,
            self.props.title.as_deref(),
            clip,
            &sides,
            &dim_flags,
            self.props.opaque,
            self.props.bg_pattern.as_ref(),
            DEFAULT_COLOR,
        );

        let child_clip = if self.props.overflow {
            clip.clone()
        } else {
            let inner_h = if has_border {
                content_height.saturating_sub(2)
            } else {
                content_height
            };
            crate::reconciler::renderer::intersect_clip(
                clip,
                &ClipRect {
                    x1: inner_x,
                    y1: inner_y,
                    x2: inner_x + inner_w,
                    y2: inner_y + inner_h,
                },
            )
        };

        let mut cy = inner_y;
        for text in &self.text_children {
            if cy >= child_clip.y2 {
                break;
            }
            paint_text_with_bg(
                buffer,
                inner_x,
                cy,
                inner_w,
                text,
                DEFAULT_COLOR,
                bg,
                Attr::NONE,
                DEFAULT_COLOR,
                &child_clip,
            );
            cy += 1;
        }

        for child in &self.children {
            if cy >= child_clip.y2 {
                break;
            }
            child.paint(buffer, inner_x, cy, inner_w, &child_clip);
            cy += child.natural_height(inner_w);
        }
    }

    fn natural_height(&self, width: usize) -> usize {
        let border_add = if self.props.border { 2 } else { 0 };
        let text_lines = self.text_children.len();
        let child_lines: usize = self
            .children
            .iter()
            .map(|c| {
                let inner_w = if self.props.border {
                    width.saturating_sub(2)
                } else {
                    width
                };
                c.natural_height(inner_w)
            })
            .sum();
        let content = text_lines.max(child_lines).max(1);
        content + border_add
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_box_builder() {
        let box_comp = BoxComponent::new()
            .with_title("My Box")
            .with_border(Some("blue"))
            .with_flex_grow(1.0)
            .with_padding(1.0);

        assert_eq!(box_comp.props.title, Some("My Box".to_string()));
        assert!(box_comp.props.border);
        assert_eq!(box_comp.props.layout.flex_grow, 1.0);
    }

    #[test]
    fn test_box_children() {
        let box_comp = BoxComponent::new()
            .with_child(BoxComponent::new())
            .with_child(BoxComponent::new());

        assert_eq!(box_comp.child_count(), 2);
    }

    #[test]
    fn test_box_paint_with_border() {
        let bx = BoxComponent::new()
            .with_title("Panel")
            .with_border(Some("cyan"));
        let mut buf = ScreenBuffer::new(20, 5);
        let clip = ClipRect::full(20, 5);
        bx.paint(&mut buf, 0, 0, 20, &clip);
        assert_ne!(buf.get_code(0, 0), 0u32);
    }

    #[test]
    fn test_box_opaque() {
        let bx = BoxComponent::new()
            .with_background("blue")
            .with_opaque(true);
        let mut buf = ScreenBuffer::new(20, 5);
        let clip = ClipRect::full(20, 5);
        bx.paint(&mut buf, 0, 0, 20, &clip);
        assert_ne!(buf.get_code(0, 0), 0u32);
    }

    #[test]
    fn test_box_with_bg_pattern() {
        let bx = BoxComponent::new().with_bg_pattern(BackgroundPattern::default());
        let mut buf = ScreenBuffer::new(20, 5);
        let clip = ClipRect::full(20, 5);
        bx.paint(&mut buf, 0, 0, 20, &clip);
    }
}
