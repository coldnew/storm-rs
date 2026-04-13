//! OptionList component.

/// Option list component for compact options.
pub struct OptionList {
    pub options: Vec<String>,
    pub selected: usize,
}

impl OptionList {
    pub fn new(options: Vec<String>) -> Self {
        Self {
            options,
            selected: 0,
        }
    }

    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index.min(self.options.len().saturating_sub(1));
        self
    }

    pub fn render(&self) -> String {
        self.options
            .iter()
            .enumerate()
            .map(|(i, opt)| {
                if i == self.selected {
                    format!("[{}]", opt)
                } else {
                    opt.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(" | ")
    }
}

impl crate::reconciler::paint::Paint for OptionList {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let mut cx = x;
        for (i, opt) in self.options.iter().enumerate() {
            let is_selected = i == self.selected;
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
            if is_selected {
                if cx < clip.x2 && y >= clip.y1 && y < clip.y2 {
                    buffer.set_cell_direct(
                        cx,
                        y,
                        '[' as u32,
                        fg,
                        crate::core::types::DEFAULT_COLOR,
                        attrs,
                        crate::core::types::DEFAULT_COLOR,
                    );
                }
                cx += 1;
            }
            let text_end = (cx + opt.len()).min(x + width);
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                cx,
                y,
                text_end.saturating_sub(cx),
                opt,
                fg,
                crate::core::types::DEFAULT_COLOR,
                attrs,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            cx += opt.len();
            if is_selected {
                if cx < clip.x2 && y >= clip.y1 && y < clip.y2 {
                    buffer.set_cell_direct(
                        cx,
                        y,
                        ']' as u32,
                        fg,
                        crate::core::types::DEFAULT_COLOR,
                        attrs,
                        crate::core::types::DEFAULT_COLOR,
                    );
                }
                cx += 1;
            }
            if i < self.options.len() - 1 {
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    cx,
                    y,
                    3,
                    " | ",
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::NONE,
                    crate::core::types::DEFAULT_COLOR,
                    clip,
                );
                cx += 3;
            }
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}
