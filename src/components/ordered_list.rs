//! OrderedList component.

/// Ordered list item.
#[derive(Debug, Clone)]
pub struct OrderedListItem {
    pub text: String,
    pub children: Vec<String>,
}

impl OrderedListItem {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            children: Vec::new(),
        }
    }

    pub fn with_child(mut self, child: &str) -> Self {
        self.children.push(child.to_string());
        self
    }
}

/// Ordered list component.
pub struct OrderedList {
    pub items: Vec<OrderedListItem>,
}

impl OrderedList {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn with_item(mut self, item: OrderedListItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn render(&self) -> String {
        let mut out = Vec::new();
        for (i, item) in self.items.iter().enumerate() {
            out.push(format!("{}. {}", i + 1, item.text));
            for child in &item.children {
                out.push(format!("   - {}", child));
            }
        }
        out.join("\n")
    }
}

impl Default for OrderedList {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::reconciler::paint::Paint for OrderedList {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let fg = crate::core::types::DEFAULT_COLOR;
        let mut row = 0usize;
        for (i, item) in self.items.iter().enumerate() {
            let line = format!("{}. {}", i + 1, item.text);
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                y + row,
                width,
                &line,
                fg,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            row += 1;
            for child in &item.children {
                let child_line = format!("   - {}", child);
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    x,
                    y + row,
                    width,
                    &child_line,
                    fg,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::DIM,
                    crate::core::types::DEFAULT_COLOR,
                    clip,
                );
                row += 1;
            }
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        self.items.iter().map(|item| 1 + item.children.len()).sum()
    }
}
