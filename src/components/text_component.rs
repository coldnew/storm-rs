//! Text component - text rendering with wrapping and styling.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{paint_styled_runs, wrap_text, ClipRect, StyledRun, WrapMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextWrap {
    #[default]
    Wrap,
    Truncate,
    Ellipsis,
    NoWrap,
}

fn text_wrap_to_wrap_mode(tw: TextWrap) -> WrapMode {
    match tw {
        TextWrap::Wrap => WrapMode::Wrap,
        TextWrap::Truncate => WrapMode::TruncateEnd,
        TextWrap::Ellipsis => WrapMode::TruncateEnd,
        TextWrap::NoWrap => WrapMode::TruncateEnd,
    }
}

#[derive(Debug, Clone, Default)]
pub struct TextProps {
    pub content: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub dim: bool,
    pub strikethrough: bool,
    pub inverse: bool,
    pub color: Option<String>,
    pub bg_color: Option<String>,
    pub wrap: TextWrap,
    pub max_width: Option<usize>,
    pub underline_color: Option<String>,
    pub wrap_mode: Option<WrapMode>,
}

pub struct TextComponent {
    pub props: TextProps,
}

impl TextComponent {
    pub fn new(content: &str) -> Self {
        Self {
            props: TextProps {
                content: content.to_string(),
                ..Default::default()
            },
        }
    }

    pub fn bold(mut self) -> Self {
        self.props.bold = true;
        self
    }

    pub fn italic(mut self) -> Self {
        self.props.italic = true;
        self
    }

    pub fn underline(mut self) -> Self {
        self.props.underline = true;
        self
    }

    pub fn dim(mut self) -> Self {
        self.props.dim = true;
        self
    }

    pub fn strikethrough(mut self) -> Self {
        self.props.strikethrough = true;
        self
    }

    pub fn inverse(mut self) -> Self {
        self.props.inverse = true;
        self
    }

    pub fn color(mut self, color: &str) -> Self {
        self.props.color = Some(color.to_string());
        self
    }

    pub fn bg_color(mut self, color: &str) -> Self {
        self.props.bg_color = Some(color.to_string());
        self
    }

    pub fn wrap(mut self, mode: TextWrap) -> Self {
        self.props.wrap = mode;
        self
    }

    pub fn max_width(mut self, width: usize) -> Self {
        self.props.max_width = Some(width);
        self
    }

    pub fn underline_color(mut self, color: &str) -> Self {
        self.props.underline_color = Some(color.to_string());
        self
    }

    pub fn wrap_mode(mut self, mode: WrapMode) -> Self {
        self.props.wrap_mode = Some(mode);
        self
    }

    fn resolve_attrs(&self) -> u8 {
        let mut a = Attr::NONE;
        if self.props.bold {
            a |= Attr::BOLD;
        }
        if self.props.dim {
            a |= Attr::DIM;
        }
        if self.props.italic {
            a |= Attr::ITALIC;
        }
        if self.props.underline {
            a |= Attr::UNDERLINE;
        }
        if self.props.strikethrough {
            a |= Attr::STRIKETHROUGH;
        }
        if self.props.inverse {
            a |= Attr::INVERSE;
        }
        a
    }

    fn resolve_fg(&self) -> i32 {
        self.props
            .color
            .as_ref()
            .map(|c| parse_color(c.clone()))
            .unwrap_or(DEFAULT_COLOR)
    }

    fn resolve_bg(&self) -> i32 {
        self.props
            .bg_color
            .as_ref()
            .map(|c| parse_color(c.clone()))
            .unwrap_or(DEFAULT_COLOR)
    }

    fn resolve_ul_color(&self) -> i32 {
        self.props
            .underline_color
            .as_ref()
            .map(|c| parse_color(c.clone()))
            .unwrap_or(DEFAULT_COLOR)
    }

    pub fn render(&self) -> String {
        let mut parts = Vec::new();

        if self.props.bold {
            parts.push("\x1b[1m".to_string());
        }
        if self.props.dim {
            parts.push("\x1b[2m".to_string());
        }
        if self.props.italic {
            parts.push("\x1b[3m".to_string());
        }
        if self.props.underline {
            parts.push("\x1b[4m".to_string());
        }
        if self.props.strikethrough {
            parts.push("\x1b[9m".to_string());
        }

        parts.push(self.props.content.clone());
        parts.push("\x1b[0m".to_string());

        parts.concat()
    }
}

impl Paint for TextComponent {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let fg = self.resolve_fg();
        let bg = self.resolve_bg();
        let attrs = self.resolve_attrs();
        let ul_color = self.resolve_ul_color();
        let wm = self
            .props
            .wrap_mode
            .unwrap_or_else(|| text_wrap_to_wrap_mode(self.props.wrap));

        let run = StyledRun {
            text: self.props.content.clone(),
            fg,
            bg,
            attrs,
            ul_color,
        };

        paint_styled_runs(buffer, x, y, width, &[run], wm, DEFAULT_COLOR, clip);
    }

    fn natural_height(&self, width: usize) -> usize {
        if width == 0 {
            return 1;
        }
        let wm = self
            .props
            .wrap_mode
            .unwrap_or_else(|| text_wrap_to_wrap_mode(self.props.wrap));
        match wm {
            WrapMode::Wrap => {
                let lines = wrap_text(&self.props.content, width);
                if lines.is_empty() {
                    1
                } else {
                    lines.len()
                }
            }
            _ => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_basic() {
        let text = TextComponent::new("hello");
        assert_eq!(text.props.content, "hello");
    }

    #[test]
    fn test_text_styled() {
        let text = TextComponent::new("hello").bold().color("red").underline();

        assert!(text.props.bold);
        assert!(text.props.underline);
        assert_eq!(text.props.color, Some("red".to_string()));

        let rendered = text.render();
        assert!(rendered.contains("\x1b[1m"));
        assert!(rendered.contains("\x1b[4m"));
        assert!(rendered.contains("hello"));
    }

    #[test]
    fn test_text_wrap_modes() {
        let text = TextComponent::new("hello").wrap(TextWrap::Ellipsis);
        assert_eq!(text.props.wrap, TextWrap::Ellipsis);
    }

    #[test]
    fn test_text_natural_height() {
        let text = TextComponent::new("hello");
        assert_eq!(text.natural_height(80), 1);

        let text2 = TextComponent::new("hello\nworld");
        assert_eq!(text2.natural_height(80), 2);

        let text3 = TextComponent::new("abcdefghijklmnop");
        assert_eq!(text3.natural_height(8), 2);
    }

    #[test]
    fn test_text_paint_to_buffer() {
        let text = TextComponent::new("Hi").bold().color("cyan");
        let mut buf = ScreenBuffer::new(20, 3);
        let clip = ClipRect::full(20, 3);
        text.paint(&mut buf, 0, 0, 20, &clip);
        assert_ne!(buf.get_code(0, 0), 0u32);
    }

    #[test]
    fn test_text_underline_color() {
        let text = TextComponent::new("hi").underline_color("red");
        assert_eq!(text.props.underline_color, Some("red".to_string()));
    }

    #[test]
    fn test_text_wrap_mode_override() {
        let text = TextComponent::new("hello").wrap_mode(WrapMode::TruncateMiddle);
        assert_eq!(text.props.wrap_mode, Some(WrapMode::TruncateMiddle));
    }

    #[test]
    fn test_text_inverse() {
        let text = TextComponent::new("hello").inverse();
        assert!(text.props.inverse);
    }
}
