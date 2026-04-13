//! Stepper component.

/// Stepper component for multi-step workflows.
pub struct Stepper {
    pub steps: Vec<String>,
    pub current: usize,
}

impl Stepper {
    pub fn new(steps: Vec<String>) -> Self {
        Self { steps, current: 0 }
    }

    pub fn current(mut self, current: usize) -> Self {
        self.current = current.min(self.steps.len().saturating_sub(1));
        self
    }

    pub fn render(&self) -> String {
        self.steps
            .iter()
            .enumerate()
            .map(|(i, s)| {
                if i < self.current {
                    format!("✓ {}", s)
                } else if i == self.current {
                    format!("> {}", s)
                } else {
                    format!("  {}", s)
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl crate::reconciler::paint::Paint for Stepper {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        if self.steps.is_empty() {
            return;
        }
        let active_fg = crate::core::types::parse_color(Some("cyan".to_string()));
        let done_fg = crate::core::types::parse_color(Some("green".to_string()));
        let inactive_fg = crate::core::types::parse_color(Some("gray".to_string()));
        let connector_fg = crate::core::types::parse_color(Some("gray".to_string()));
        let mut cx = x;
        for (i, step) in self.steps.iter().enumerate() {
            let num = format!("{}", i + 1);
            let (fg, attrs) = if i < self.current {
                (done_fg, crate::core::types::Attr::BOLD)
            } else if i == self.current {
                (active_fg, crate::core::types::Attr::BOLD)
            } else {
                (inactive_fg, crate::core::types::Attr::NONE)
            };
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                cx,
                y,
                width.saturating_sub(cx - x),
                &num,
                fg,
                crate::core::types::DEFAULT_COLOR,
                attrs,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            cx += num.len() + 1;
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                cx,
                y,
                width.saturating_sub(cx - x),
                step,
                fg,
                crate::core::types::DEFAULT_COLOR,
                attrs,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            cx += step.len();
            if i < self.steps.len() - 1 {
                let sep = " \u{2500}\u{2500}\u{2500} ";
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    cx,
                    y,
                    width.saturating_sub(cx - x),
                    sep,
                    connector_fg,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::DIM,
                    crate::core::types::DEFAULT_COLOR,
                    clip,
                );
                cx += sep.len();
            }
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}
