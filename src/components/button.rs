//! Button component.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, BorderStyle, DEFAULT_COLOR};
use crate::core::unicode::string_width;
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{
    paint_box_full, paint_text_with_bg, BorderDimFlags, BorderSideFlags, ClipRect,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonState {
    Normal,
    Focused,
    Pressed,
    Disabled,
}

#[derive(Debug, Clone, Default)]
pub struct ButtonProps {
    pub label: String,
    pub variant: String,
    pub is_focused: bool,
    pub is_disabled: bool,
}

pub struct Button {
    pub props: ButtonProps,
    pub state: ButtonState,
}

impl Button {
    pub fn new(label: &str) -> Self {
        Self {
            props: ButtonProps {
                label: label.to_string(),
                variant: "default".to_string(),
                is_focused: false,
                is_disabled: false,
            },
            state: ButtonState::Normal,
        }
    }

    pub fn focused(mut self, focused: bool) -> Self {
        self.props.is_focused = focused;
        self.state = if focused {
            ButtonState::Focused
        } else {
            ButtonState::Normal
        };
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.props.is_disabled = disabled;
        self.state = if disabled {
            ButtonState::Disabled
        } else {
            ButtonState::Normal
        };
        self
    }

    pub fn variant(mut self, variant: &str) -> Self {
        self.props.variant = variant.to_string();
        self
    }

    pub fn render(&self) -> String {
        let mut parts = Vec::new();

        match self.state {
            ButtonState::Disabled => {
                parts.push("\x1b[2m".to_string());
                parts.push(format!("[ {} ]", self.props.label));
                parts.push("\x1b[0m".to_string());
            }
            ButtonState::Focused => {
                parts.push("\x1b[7m".to_string());
                parts.push(format!("[ {} ]", self.props.label));
                parts.push("\x1b[0m".to_string());
            }
            _ => {
                parts.push(format!("[ {} ]", self.props.label));
            }
        }

        parts.concat()
    }
}

impl Paint for Button {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let fg = parse_color(self.props.variant.clone());
        let bg = DEFAULT_COLOR;
        let border_style = if self.props.is_focused {
            BorderStyle::Double
        } else {
            BorderStyle::Round
        };
        let border_color = if self.props.is_disabled {
            parse_color(Some("gray".to_string()))
        } else if self.props.is_focused {
            parse_color(Some("cyan".to_string()))
        } else {
            parse_color(Some("white".to_string()))
        };
        let attrs = if self.props.is_disabled {
            Attr::DIM
        } else if self.props.is_focused {
            Attr::BOLD
        } else {
            Attr::NONE
        };

        paint_box_full(
            buffer,
            x,
            y,
            width,
            1,
            Some(border_style),
            border_color,
            bg,
            None,
            clip,
            &BorderSideFlags::all(),
            &BorderDimFlags::none(),
            false,
            None,
            DEFAULT_COLOR,
        );

        let label_width = string_width(&self.props.label);
        let label_x = x + (width.saturating_sub(label_width)) / 2;
        let label_fg = if self.props.is_disabled {
            parse_color(Some("gray".to_string()))
        } else {
            fg
        };
        paint_text_with_bg(
            buffer,
            label_x,
            y,
            label_width,
            &self.props.label,
            label_fg,
            bg,
            attrs,
            DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_button_normal() {
        let btn = Button::new("OK");
        let rendered = btn.render();
        assert_eq!(rendered, "[ OK ]");
    }

    #[test]
    fn test_button_focused() {
        let btn = Button::new("OK").focused(true);
        let rendered = btn.render();
        assert!(rendered.contains("\x1b[7m"));
        assert!(rendered.contains("[ OK ]"));
    }

    #[test]
    fn test_button_disabled() {
        let btn = Button::new("OK").disabled(true);
        let rendered = btn.render();
        assert!(rendered.contains("\x1b[2m"));
    }

    #[test]
    fn test_button_paint_to_buffer() {
        let btn = Button::new("OK").focused(true);
        let mut buf = ScreenBuffer::new(20, 3);
        let clip = ClipRect::full(20, 3);
        btn.paint(&mut buf, 0, 0, 8, &clip);
        assert_ne!(buf.get_code(0, 0), 0u32);
    }
}
