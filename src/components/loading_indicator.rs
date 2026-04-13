//! LoadingIndicator component.

/// Loading indicator component.
pub struct LoadingIndicator {
    pub label: String,
    pub frame: usize,
}

impl LoadingIndicator {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            frame: 0,
        }
    }

    pub fn frame(mut self, frame: usize) -> Self {
        self.frame = frame;
        self
    }

    pub fn render(&self) -> String {
        const FRAMES: [&str; 4] = ["-", "\\", "|", "/"];
        let glyph = FRAMES[self.frame % FRAMES.len()];
        format!("{} {}", glyph, self.label)
    }
}

impl crate::reconciler::paint::Paint for LoadingIndicator {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        const FRAMES: [&str; 4] = ["-", "\\", "|", "/"];
        let glyph = FRAMES[self.frame % FRAMES.len()];
        let text = format!("{} {}", glyph, self.label);
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            width,
            &text,
            crate::core::types::parse_color(Some("yellow".to_string())),
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::BOLD,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}
