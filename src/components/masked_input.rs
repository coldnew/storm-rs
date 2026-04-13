//! MaskedInput component.

/// Masked text input component.
pub struct MaskedInput {
    pub value: String,
    pub mask: String,
}

impl MaskedInput {
    pub fn new(mask: &str) -> Self {
        Self {
            value: String::new(),
            mask: mask.to_string(),
        }
    }

    pub fn with_value(mut self, value: &str) -> Self {
        self.value = value.to_string();
        self
    }

    pub fn render(&self) -> String {
        let mut chars = self.value.chars();
        let rendered: String = self
            .mask
            .chars()
            .map(|m| {
                if m == '#' {
                    chars.next().unwrap_or('_')
                } else {
                    m
                }
            })
            .collect();
        format!("[{}]", rendered)
    }
}

impl crate::reconciler::paint::Paint for MaskedInput {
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
        let mut chars = self.value.chars();
        let rendered: String = self
            .mask
            .chars()
            .map(|m| {
                if m == '#' {
                    chars.next().unwrap_or('_')
                } else {
                    m
                }
            })
            .collect();
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x + 2,
            y,
            width.saturating_sub(4),
            &rendered,
            crate::core::types::parse_color(Some("cyan".to_string())),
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
