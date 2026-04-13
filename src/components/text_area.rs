//! TextArea component - multi-line text input.

/// TextArea component for multi-line text input.
pub struct TextArea {
    pub value: String,
    pub placeholder: String,
    pub is_focused: bool,
    pub width: usize,
    pub height: usize,
    pub max_length: Option<usize>,
    pub is_readonly: bool,
}

impl TextArea {
    pub fn new() -> Self {
        Self {
            value: String::new(),
            placeholder: String::new(),
            is_focused: false,
            width: 40,
            height: 5,
            max_length: None,
            is_readonly: false,
        }
    }

    pub fn with_value(mut self, value: &str) -> Self {
        self.value = value.to_string();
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

    pub fn readonly(mut self, readonly: bool) -> Self {
        self.is_readonly = readonly;
        self
    }

    pub fn size(mut self, width: usize, height: usize) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn max_length(mut self, max: usize) -> Self {
        self.max_length = Some(max);
        self
    }

    pub fn line_count(&self) -> usize {
        self.value.lines().count().max(1)
    }

    pub fn render(&self) -> String {
        let mut lines = Vec::new();

        if self.is_focused {
            lines.push(format!(
                "\x1b[38;2;130;170;255m┌{}┐\x1b[0m",
                "─".repeat(self.width)
            ));
        } else {
            lines.push(format!("┌{}┐", "─".repeat(self.width)));
        }

        let display_lines: Vec<&str> = if self.value.is_empty() && !self.is_focused {
            vec![&self.placeholder]
        } else {
            self.value.lines().collect()
        };

        for i in 0..self.height {
            let content = display_lines.get(i).unwrap_or(&"");
            let truncated: String = content.chars().take(self.width).collect();
            let padded = format!("{:<width$}", truncated, width = self.width);

            if self.is_focused {
                lines.push(format!("\x1b[38;2;130;170;255m│{}\x1b[0m│", padded));
            } else {
                lines.push(format!("│{}│", padded));
            }
        }

        if self.is_focused {
            lines.push(format!(
                "\x1b[38;2;130;170;255m└{}┘\x1b[0m",
                "─".repeat(self.width)
            ));
        } else {
            lines.push(format!("└{}┘", "─".repeat(self.width)));
        }

        lines.join("\n")
    }
}

impl Default for TextArea {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::reconciler::paint::Paint for TextArea {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let border_fg = if self.is_focused {
            crate::core::types::parse_color(Some("cyan".to_string()))
        } else {
            crate::core::types::parse_color(Some("gray".to_string()))
        };
        let style = if self.is_focused {
            crate::core::types::BorderStyle::Round
        } else {
            crate::core::types::BorderStyle::Single
        };
        let total_h = self.height + 2;
        crate::reconciler::renderer::paint_box_full(
            buffer,
            x,
            y,
            width,
            total_h,
            Some(style),
            border_fg,
            crate::core::types::DEFAULT_COLOR,
            None,
            clip,
            &crate::reconciler::renderer::BorderSideFlags::all(),
            &crate::reconciler::renderer::BorderDimFlags::none(),
            false,
            None,
            crate::core::types::DEFAULT_COLOR,
        );

        let inner_x = x + 1;
        let inner_w = width.saturating_sub(2);
        let display_lines: Vec<&str> = if self.value.is_empty() && !self.is_focused {
            vec![&self.placeholder]
        } else {
            self.value.lines().collect()
        };

        for i in 0..self.height {
            let cy = y + 1 + i;
            let content = display_lines.get(i).unwrap_or(&"");
            let fg = if i < display_lines.len() && !self.value.is_empty() {
                crate::core::types::DEFAULT_COLOR
            } else {
                crate::core::types::parse_color(Some("gray".to_string()))
            };
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                inner_x,
                cy,
                inner_w,
                content,
                fg,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        self.height + 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_textarea_basic() {
        let ta = TextArea::new().with_value("Line 1\nLine 2").size(20, 3);

        assert_eq!(ta.line_count(), 2);
        let rendered = ta.render();
        assert!(rendered.contains("Line 1"));
        assert!(rendered.contains("Line 2"));
    }

    #[test]
    fn test_textarea_placeholder() {
        let ta = TextArea::new()
            .with_placeholder("Enter text...")
            .size(20, 3);

        let rendered = ta.render();
        assert!(rendered.contains("Enter text..."));
    }

    #[test]
    fn test_textarea_focused() {
        let ta = TextArea::new().focused(true);
        let rendered = ta.render();
        assert!(rendered.contains("\x1b[38;2;130;170;255m"));
    }
}
