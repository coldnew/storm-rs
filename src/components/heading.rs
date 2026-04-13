//! Heading component.

/// Heading component for section titles.
pub struct Heading {
    pub text: String,
    pub level: u8,
}

impl Heading {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            level: 1,
        }
    }

    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 6);
        self
    }

    pub fn render(&self) -> String {
        let prefix = "#".repeat(self.level as usize);
        format!("{} {}", prefix, self.text)
    }
}

impl crate::reconciler::paint::Paint for Heading {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let prefix = "#".repeat(self.level as usize);
        let line = format!("{} {}", prefix, self.text);
        let attrs = match self.level {
            1 => crate::core::types::Attr::BOLD,
            2 => crate::core::types::Attr::BOLD,
            _ => crate::core::types::Attr::NONE,
        };
        let fg = match self.level {
            1 => crate::core::types::parse_color(Some("cyan".to_string())),
            2 => crate::core::types::parse_color(Some("blue".to_string())),
            _ => crate::core::types::DEFAULT_COLOR,
        };
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            width,
            &line,
            fg,
            crate::core::types::DEFAULT_COLOR,
            attrs,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}
