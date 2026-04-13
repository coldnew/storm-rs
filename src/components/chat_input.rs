//! ChatInput component.

/// Chat-style multiline input.
pub struct ChatInput {
    pub value: String,
    pub placeholder: String,
    pub width: usize,
    pub height: usize,
}

impl ChatInput {
    pub fn new() -> Self {
        Self {
            value: String::new(),
            placeholder: "Type a message...".to_string(),
            width: 40,
            height: 3,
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

    pub fn size(mut self, width: usize, height: usize) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn render(&self) -> String {
        let text = if self.value.is_empty() {
            self.placeholder.clone()
        } else {
            self.value.clone()
        };
        let mut lines: Vec<String> = text
            .lines()
            .take(self.height)
            .map(|l| format!("{:<width$}", l, width = self.width))
            .collect();
        while lines.len() < self.height {
            lines.push(" ".repeat(self.width));
        }
        let body = lines.join("\n");
        format!(
            "┌{}┐\n{}\n└{}┘",
            "─".repeat(self.width),
            body,
            "─".repeat(self.width)
        )
    }
}

impl Default for ChatInput {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::reconciler::paint::Paint for ChatInput {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let border_color = crate::core::types::parse_color(Some("gray".to_string()));
        crate::reconciler::renderer::paint_box_full(
            buffer,
            x,
            y,
            width,
            1,
            Some(crate::core::types::BorderStyle::Round),
            border_color,
            crate::core::types::DEFAULT_COLOR,
            None,
            clip,
            &crate::reconciler::renderer::BorderSideFlags::all(),
            &crate::reconciler::renderer::BorderDimFlags::none(),
            false,
            None,
            crate::core::types::DEFAULT_COLOR,
        );
        let text = if self.value.is_empty() {
            self.placeholder.clone()
        } else {
            self.value.clone()
        };
        let text_fg = if self.value.is_empty() {
            crate::core::types::parse_color(Some("gray".to_string()))
        } else {
            crate::core::types::DEFAULT_COLOR
        };
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x + 2,
            y,
            width.saturating_sub(4),
            &text,
            text_fg,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}
