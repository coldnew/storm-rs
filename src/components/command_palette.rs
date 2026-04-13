//! CommandPalette component.

/// Command entry.
#[derive(Debug, Clone)]
pub struct CommandItem {
    pub name: String,
    pub description: String,
}

impl CommandItem {
    pub fn new(name: &str, description: &str) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
        }
    }
}

/// Command palette component.
pub struct CommandPalette {
    pub query: String,
    pub items: Vec<CommandItem>,
    pub selected: usize,
}

impl CommandPalette {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            items: Vec::new(),
            selected: 0,
        }
    }

    pub fn with_query(mut self, query: &str) -> Self {
        self.query = query.to_string();
        self
    }

    pub fn with_item(mut self, item: CommandItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected.min(self.items.len().saturating_sub(1));
        self
    }

    pub fn render(&self) -> String {
        let mut out = vec![format!("> {}", self.query)];
        for (i, item) in self.items.iter().enumerate() {
            let prefix = if i == self.selected { "->" } else { "  " };
            out.push(format!("{} {:<16} {}", prefix, item.name, item.description));
        }
        out.join("\n")
    }
}

impl Default for CommandPalette {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::reconciler::paint::Paint for CommandPalette {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let query_text = format!("> {}", self.query);
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            width,
            &query_text,
            crate::core::types::parse_color(Some("cyan".to_string())),
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::BOLD,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        let mut cy = y + 1;
        for (i, item) in self.items.iter().enumerate() {
            if cy >= clip.y2 {
                break;
            }
            let is_selected = i == self.selected;
            let prefix = if is_selected { "->" } else { "  " };
            let row_text = format!("{} {:<16} {}", prefix, item.name, item.description);
            let fg = if is_selected {
                crate::core::types::parse_color(Some("white".to_string()))
            } else {
                crate::core::types::DEFAULT_COLOR
            };
            let bg = if is_selected {
                crate::core::types::parse_color(Some("blue".to_string()))
            } else {
                crate::core::types::DEFAULT_COLOR
            };
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                cy,
                width,
                &row_text,
                fg,
                bg,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            cy += 1;
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        1 + self.items.len()
    }
}
