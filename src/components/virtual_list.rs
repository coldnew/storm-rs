//! VirtualList component.

/// Virtualized list component for large collections.
pub struct VirtualList {
    pub items: Vec<String>,
    pub viewport_height: usize,
    pub scroll_offset: usize,
}

impl VirtualList {
    pub fn new(items: Vec<String>) -> Self {
        Self {
            items,
            viewport_height: 10,
            scroll_offset: 0,
        }
    }

    pub fn viewport_height(mut self, height: usize) -> Self {
        self.viewport_height = height.max(1);
        self
    }

    pub fn scroll_offset(mut self, offset: usize) -> Self {
        self.scroll_offset = offset;
        self
    }

    pub fn visible_range(&self) -> (usize, usize) {
        let start = self.scroll_offset.min(self.items.len());
        let end = (start + self.viewport_height).min(self.items.len());
        (start, end)
    }

    pub fn render(&self) -> String {
        let (start, end) = self.visible_range();
        self.items[start..end].join("\n")
    }
}

impl crate::reconciler::paint::Paint for VirtualList {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let (start, end) = self.visible_range();
        for (i, item) in self.items[start..end].iter().enumerate() {
            let cy = y + i;
            if cy >= clip.y2 {
                break;
            }
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                cy,
                width,
                item,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        let (start, end) = self.visible_range();
        end - start
    }
}
