//! InlineDiff component.

/// Inline diff renderer for old/new strings.
pub struct InlineDiff {
    pub old: String,
    pub new: String,
}

impl InlineDiff {
    pub fn new(old: &str, new: &str) -> Self {
        Self {
            old: old.to_string(),
            new: new.to_string(),
        }
    }

    pub fn render(&self) -> String {
        if self.old == self.new {
            return format!("  {}", self.new);
        }
        format!("- {}\n+ {}", self.old, self.new)
    }
}

impl crate::reconciler::paint::Paint for InlineDiff {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        if self.old == self.new {
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                y,
                width,
                &format!("  {}", self.new),
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
        } else {
            let red = crate::core::types::parse_color(Some("red".to_string()));
            let green = crate::core::types::parse_color(Some("green".to_string()));
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                y,
                width,
                &format!("- {}", self.old),
                red,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                y + 1,
                width,
                &format!("+ {}", self.new),
                green,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        if self.old == self.new {
            1
        } else {
            2
        }
    }
}
