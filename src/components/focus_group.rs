//! FocusGroup component.

/// Focus group for grouping focusable items.
pub struct FocusGroup {
    pub items: Vec<String>,
    pub focused: usize,
    pub wrap: bool,
}

impl FocusGroup {
    pub fn new(items: Vec<String>) -> Self {
        Self {
            items,
            focused: 0,
            wrap: true,
        }
    }

    pub fn focused(mut self, focused: usize) -> Self {
        if focused < self.items.len() {
            self.focused = focused;
        }
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn focus_next(&mut self) {
        if self.items.is_empty() {
            return;
        }
        if self.focused + 1 < self.items.len() {
            self.focused += 1;
        } else if self.wrap {
            self.focused = 0;
        }
    }

    pub fn focus_prev(&mut self) {
        if self.items.is_empty() {
            return;
        }
        if self.focused > 0 {
            self.focused -= 1;
        } else if self.wrap {
            self.focused = self.items.len() - 1;
        }
    }

    pub fn render(&self) -> String {
        self.items
            .iter()
            .enumerate()
            .map(|(idx, item)| {
                if idx == self.focused {
                    format!("\x1b[7m{}\x1b[0m", item)
                } else {
                    item.clone()
                }
            })
            .collect::<Vec<_>>()
            .join("  ")
    }
}

impl crate::reconciler::paint::Paint for FocusGroup {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let mut cx = x;
        for (i, item) in self.items.iter().enumerate() {
            if i > 0 {
                cx += 2;
            }
            let is_focused = i == self.focused;
            let fg = if is_focused {
                crate::core::types::parse_color(Some("cyan".to_string()))
            } else {
                crate::core::types::DEFAULT_COLOR
            };
            let attrs = if is_focused {
                crate::core::types::Attr::BOLD
            } else {
                crate::core::types::Attr::NONE
            };
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                cx,
                y,
                item.len(),
                item,
                fg,
                crate::core::types::DEFAULT_COLOR,
                attrs,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            cx += item.len();
            if cx >= x + width {
                break;
            }
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}
