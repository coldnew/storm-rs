//! SelectInput component.

use super::select::Select;

/// Select input combines a label and select dropdown.
pub struct SelectInput {
    pub label: Option<String>,
    pub select: Select,
}

impl SelectInput {
    pub fn new(options: Vec<String>) -> Self {
        Self {
            label: None,
            select: Select::new(options),
        }
    }

    pub fn label(mut self, label: &str) -> Self {
        self.label = Some(label.to_string());
        self
    }

    pub fn selected(mut self, index: usize) -> Self {
        self.select = self.select.with_selected(index);
        self
    }

    pub fn max_visible(mut self, count: usize) -> Self {
        self.select = self.select.with_max_visible(count);
        self
    }

    pub fn render(&self) -> String {
        match &self.label {
            Some(label) => format!("{}: {}", label, self.select.render()),
            None => self.select.render(),
        }
    }
}

impl crate::reconciler::paint::Paint for SelectInput {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let mut offset = 0;
        if let Some(ref label) = self.label {
            let label_fg = crate::core::types::parse_color(Some("cyan".to_string()));
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                y,
                label.len(),
                label,
                label_fg,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::BOLD,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x + label.len(),
                y,
                2,
                ": ",
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            offset = label.len() + 2;
        }
        self.select
            .paint(buffer, x + offset, y, width.saturating_sub(offset), clip);
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}
