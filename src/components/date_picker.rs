//! DatePicker component.

/// Date picker component built on a compact date string.
pub struct DatePicker {
    pub value: String,
    pub placeholder: String,
}

impl DatePicker {
    pub fn new() -> Self {
        Self {
            value: String::new(),
            placeholder: "YYYY-MM-DD".to_string(),
        }
    }

    pub fn with_value(mut self, value: &str) -> Self {
        self.value = value.to_string();
        self
    }

    pub fn render(&self) -> String {
        let text = if self.value.is_empty() {
            self.placeholder.as_str()
        } else {
            self.value.as_str()
        };
        format!("[{}]", text)
    }
}

impl Default for DatePicker {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::reconciler::paint::Paint for DatePicker {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let border_color = crate::core::types::parse_color(Some("cyan".to_string()));
        crate::reconciler::renderer::paint_box_full(
            buffer,
            x,
            y,
            width,
            10,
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
            self.placeholder.as_str()
        } else {
            self.value.as_str()
        };
        let text_fg = if self.value.is_empty() {
            crate::core::types::parse_color(Some("gray".to_string()))
        } else {
            crate::core::types::DEFAULT_COLOR
        };
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x + 2,
            y + 1,
            width.saturating_sub(4),
            text,
            text_fg,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        crate::reconciler::renderer::paint_hline(
            buffer,
            y + 2,
            x + 1,
            x + width - 2,
            '─',
            border_color,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        10
    }
}
