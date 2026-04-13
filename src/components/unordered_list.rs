//! UnorderedList component.

/// Unordered list component.
pub struct UnorderedList {
    pub items: Vec<String>,
}

impl UnorderedList {
    pub fn new(items: Vec<String>) -> Self {
        Self { items }
    }

    pub fn render(&self) -> String {
        self.items
            .iter()
            .map(|item| format!("- {}", item))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl crate::reconciler::paint::Paint for UnorderedList {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let fg = crate::core::types::DEFAULT_COLOR;
        for (i, item) in self.items.iter().enumerate() {
            let line = format!("\u{2022} {}", item);
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                y + i,
                width,
                &line,
                fg,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        self.items.len()
    }
}
