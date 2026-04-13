//! Placeholder component.

/// Placeholder component for empty states.
pub struct Placeholder {
    pub title: String,
    pub hint: Option<String>,
}

impl Placeholder {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            hint: None,
        }
    }

    pub fn hint(mut self, hint: &str) -> Self {
        self.hint = Some(hint.to_string());
        self
    }

    pub fn render(&self) -> String {
        match &self.hint {
            Some(h) => format!("{}\n{}", self.title, h),
            None => self.title.clone(),
        }
    }
}

impl crate::reconciler::paint::Paint for Placeholder {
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
        let label = match &self.hint {
            Some(h) => format!("{}: {}", self.title, h),
            None => self.title.clone(),
        };
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x + 2,
            y,
            width.saturating_sub(4),
            &label,
            crate::core::types::parse_color(Some("gray".to_string())),
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::DIM,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}
