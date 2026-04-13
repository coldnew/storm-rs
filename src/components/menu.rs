//! Menu component.

/// Menu item.
#[derive(Debug, Clone)]
pub struct MenuItem {
    pub label: String,
}

impl MenuItem {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
        }
    }
}

/// Vertical menu component.
pub struct Menu {
    pub items: Vec<MenuItem>,
    pub selected: usize,
}

impl Menu {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            selected: 0,
        }
    }

    pub fn with_item(mut self, item: MenuItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected.min(self.items.len().saturating_sub(1));
        self
    }

    pub fn render(&self) -> String {
        self.items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                if i == self.selected {
                    format!("\x1b[7m {} \x1b[0m", item.label)
                } else {
                    format!(" {} ", item.label)
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl Default for Menu {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::reconciler::paint::Paint for Menu {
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
            if cy >= clip.y2 {
                break;
            }
            let is_selected = i == self.selected;
            let (fg, bg, attrs) = if is_selected {
                (
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::parse_color(Some("cyan".to_string())),
                    crate::core::types::Attr::BOLD,
                )
            } else {
                (
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::NONE,
                )
            };
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x + 1,
                cy,
                width.saturating_sub(2),
                &item.label,
                fg,
                bg,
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
