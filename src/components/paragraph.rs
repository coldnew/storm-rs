//! Paragraph component.

/// Paragraph component for body text.
pub struct Paragraph {
    pub text: String,
}

impl Paragraph {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
        }
    }

    pub fn render(&self) -> String {
        self.text.clone()
    }
}

impl crate::reconciler::paint::Paint for Paragraph {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            width,
            &self.text,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, width: usize) -> usize {
        if width == 0 || self.text.is_empty() {
            return 1;
        }
        let lines: Vec<&str> = self.text.split('\n').collect();
        let mut total = 0;
        for line in lines {
            let line_width = crate::core::unicode::string_width(line);
            total += if line_width == 0 {
                1
            } else {
                (line_width + width - 1) / width
            };
        }
        total.max(1)
    }
}
