//! ContentSwitcher component.

/// Content switcher for tab-like toggles.
pub struct ContentSwitcher {
    pub options: Vec<String>,
    pub active: usize,
}

impl ContentSwitcher {
    pub fn new(options: Vec<String>) -> Self {
        Self { options, active: 0 }
    }

    pub fn active(mut self, idx: usize) -> Self {
        self.active = idx.min(self.options.len().saturating_sub(1));
        self
    }

    pub fn render(&self) -> String {
        self.options
            .iter()
            .enumerate()
            .map(|(i, o)| {
                if i == self.active {
                    format!("[{}]", o)
                } else {
                    o.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(" | ")
    }
}

impl crate::reconciler::paint::Paint for ContentSwitcher {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let mut cx = x;
        for (i, option) in self.options.iter().enumerate() {
            if cx >= x + width {
                break;
            }
            let is_active = i == self.active;
            if i > 0 {
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    cx,
                    y,
                    3,
                    " | ",
                    crate::core::types::parse_color(Some("gray".to_string())),
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::NONE,
                    crate::core::types::DEFAULT_COLOR,
                    clip,
                );
                cx += 3;
            }
            let label = if is_active {
                format!("[{}]", option)
            } else {
                option.clone()
            };
            let fg = if is_active {
                crate::core::types::parse_color(Some("cyan".to_string()))
            } else {
                crate::core::types::DEFAULT_COLOR
            };
            let attrs = if is_active {
                crate::core::types::Attr::BOLD
            } else {
                crate::core::types::Attr::NONE
            };
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                cx,
                y,
                label.len(),
                &label,
                fg,
                crate::core::types::DEFAULT_COLOR,
                attrs,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            cx += label.len();
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}
