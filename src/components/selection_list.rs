//! SelectionList component.

/// Selection list with multi-select support.
pub struct SelectionList {
    pub items: Vec<String>,
    pub selected: Vec<usize>,
}

impl SelectionList {
    pub fn new(items: Vec<String>) -> Self {
        Self {
            items,
            selected: Vec::new(),
        }
    }

    pub fn with_selected(mut self, selected: Vec<usize>) -> Self {
        self.selected = selected;
        self
    }

    pub fn render(&self) -> String {
        self.items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                if self.selected.contains(&i) {
                    format!("[x] {}", item)
                } else {
                    format!("[ ] {}", item)
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl crate::reconciler::paint::Paint for SelectionList {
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
            let is_selected = self.selected.contains(&i);
            let indicator = if is_selected { "\u{2611}" } else { "\u{2610}" };
            let ind_fg = if is_selected {
                crate::core::types::parse_color(Some("green".to_string()))
            } else {
                crate::core::types::DEFAULT_COLOR
            };
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                cy,
                3,
                indicator,
                ind_fg,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x + 4,
                cy,
                width.saturating_sub(4),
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
        self.items.len()
    }
}
