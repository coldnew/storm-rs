//! ListView component.

/// List item for ListView.
#[derive(Debug, Clone)]
pub struct ListViewItem {
    pub title: String,
    pub description: String,
}

impl ListViewItem {
    pub fn new(title: &str, description: &str) -> Self {
        Self {
            title: title.to_string(),
            description: description.to_string(),
        }
    }
}

/// ListView component.
pub struct ListView {
    pub items: Vec<ListViewItem>,
    pub selected: Option<usize>,
}

impl ListView {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            selected: None,
        }
    }

    pub fn with_item(mut self, item: ListViewItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn selected(mut self, index: usize) -> Self {
        if index < self.items.len() {
            self.selected = Some(index);
        }
        self
    }

    pub fn render(&self) -> String {
        self.items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let prefix = if self.selected == Some(i) { "->" } else { "  " };
                format!("{} {:<10} {}", prefix, item.title, item.description)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl Default for ListView {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::reconciler::paint::Paint for ListView {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        for (i, item) in self.items.iter().enumerate() {
            let cy = y + i;
            let is_selected = self.selected == Some(i);
            let fg = if is_selected {
                crate::core::types::parse_color(Some("cyan".to_string()))
            } else {
                crate::core::types::DEFAULT_COLOR
            };
            let attrs = if is_selected {
                crate::core::types::Attr::BOLD
            } else {
                crate::core::types::Attr::NONE
            };
            let prefix = if is_selected { "\u{25B6}" } else { " " };
            let line = format!("{} {:<10} {}", prefix, item.title, item.description);
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                cy,
                width,
                &line,
                fg,
                crate::core::types::DEFAULT_COLOR,
                attrs,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        self.items.len()
    }
}
