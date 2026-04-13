//! TextInput component - editable text field.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, BorderStyle, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{
    paint_box_full, paint_text_with_bg, BorderDimFlags, BorderSideFlags, ClipRect,
};

/// TextInput component for user text input.
pub struct TextInput {
    pub value: String,
    pub placeholder: String,
    pub is_focused: bool,
    pub cursor_pos: usize,
    pub max_length: Option<usize>,
    pub is_password: bool,
    pub width: usize,
}

impl TextInput {
    pub fn new() -> Self {
        Self {
            value: String::new(),
            placeholder: String::new(),
            is_focused: false,
            cursor_pos: 0,
            max_length: None,
            is_password: false,
            width: 30,
        }
    }

    pub fn with_value(mut self, value: &str) -> Self {
        self.value = value.to_string();
        self.cursor_pos = self.value.len();
        self
    }

    pub fn with_placeholder(mut self, placeholder: &str) -> Self {
        self.placeholder = placeholder.to_string();
        self
    }

    pub fn focused(mut self, focused: bool) -> Self {
        self.is_focused = focused;
        self
    }

    pub fn password(mut self, is_password: bool) -> Self {
        self.is_password = is_password;
        self
    }

    pub fn max_length(mut self, max: usize) -> Self {
        self.max_length = Some(max);
        self
    }

    pub fn width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }

    pub fn insert_char(&mut self, ch: char) {
        if let Some(max) = self.max_length {
            if self.value.len() >= max {
                return;
            }
        }
        self.value.insert(self.cursor_pos, ch);
        self.cursor_pos += 1;
    }

    pub fn backspace(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
            self.value.remove(self.cursor_pos);
        }
    }

    pub fn delete(&mut self) {
        if self.cursor_pos < self.value.len() {
            self.value.remove(self.cursor_pos);
        }
    }

    pub fn move_left(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
        }
    }

    pub fn move_right(&mut self) {
        if self.cursor_pos < self.value.len() {
            self.cursor_pos += 1;
        }
    }

    pub fn render(&self) -> String {
        let mut parts = Vec::new();

        // Border
        if self.is_focused {
            parts.push("\x1b[38;2;130;170;255m".to_string());
        }

        parts.push("[".to_string());

        let display_value = if self.is_password {
            "•".repeat(self.value.len())
        } else {
            self.value.clone()
        };

        let display = if display_value.is_empty() && !self.is_focused {
            self.placeholder.clone()
        } else {
            display_value
        };

        let padded = format!("{:<width$}", display, width = self.width);
        parts.push(padded);
        parts.push("]".to_string());

        if self.is_focused {
            parts.push("\x1b[0m".to_string());
        }

        parts.concat()
    }
}

impl Default for TextInput {
    fn default() -> Self {
        Self::new()
    }
}

impl Paint for TextInput {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let border_fg = if self.is_focused {
            parse_color(Some("cyan".to_string()))
        } else {
            parse_color(Some("gray".to_string()))
        };
        let style = if self.is_focused {
            BorderStyle::Round
        } else {
            BorderStyle::Single
        };
        paint_box_full(
            buffer,
            x,
            y,
            width,
            1,
            Some(style),
            border_fg,
            DEFAULT_COLOR,
            None,
            clip,
            &BorderSideFlags::all(),
            &BorderDimFlags::none(),
            false,
            None,
            DEFAULT_COLOR,
        );

        let display_value = if self.is_password {
            "\u{2022}".repeat(self.value.len())
        } else {
            self.value.clone()
        };
        let display = if display_value.is_empty() && !self.is_focused {
            self.placeholder.clone()
        } else {
            display_value.clone()
        };
        let inner_x = x + 1;
        let inner_w = width.saturating_sub(2);
        let fg = if display_value.is_empty() && !self.is_focused {
            parse_color(Some("gray".to_string()))
        } else {
            DEFAULT_COLOR
        };
        paint_text_with_bg(
            buffer,
            inner_x,
            y,
            inner_w,
            &display,
            fg,
            DEFAULT_COLOR,
            Attr::NONE,
            DEFAULT_COLOR,
            clip,
        );

        if self.is_focused {
            let cursor_x = inner_x + self.cursor_pos.min(inner_w);
            if cursor_x < clip.x2 && y >= clip.y1 && y < clip.y2 {
                buffer.set_cell_direct(
                    cursor_x,
                    y,
                    ' ' as u32,
                    DEFAULT_COLOR,
                    parse_color(Some("cyan".to_string())),
                    Attr::NONE,
                    DEFAULT_COLOR,
                );
            }
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_input() {
        let input = TextInput::new()
            .with_value("hello")
            .with_placeholder("Enter text")
            .width(20);

        assert_eq!(input.value, "hello");
        assert_eq!(input.cursor_pos, 5);

        let rendered = input.render();
        assert!(rendered.contains("hello"));
    }

    #[test]
    fn test_text_input_edit() {
        let mut input = TextInput::new().with_value("hello");
        input.backspace();
        assert_eq!(input.value, "hell");
        assert_eq!(input.cursor_pos, 4);

        input.insert_char('o');
        assert_eq!(input.value, "hello");
    }

    #[test]
    fn test_text_input_password() {
        let input = TextInput::new().with_value("secret").password(true);

        let rendered = input.render();
        assert!(rendered.contains("••••••"));
        assert!(!rendered.contains("secret"));
    }

    #[test]
    fn test_text_input_max_length() {
        let mut input = TextInput::new().max_length(3).with_value("ab");
        input.insert_char('c');
        assert_eq!(input.value, "abc");
        input.insert_char('d');
        assert_eq!(input.value, "abc");
    }
}
