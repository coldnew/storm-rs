//! DiffView component.

/// Diff line item.
#[derive(Debug, Clone)]
pub struct DiffLine {
    pub old: Option<String>,
    pub new: Option<String>,
}

impl DiffLine {
    pub fn unchanged(text: &str) -> Self {
        Self {
            old: Some(text.to_string()),
            new: Some(text.to_string()),
        }
    }

    pub fn added(text: &str) -> Self {
        Self {
            old: None,
            new: Some(text.to_string()),
        }
    }

    pub fn removed(text: &str) -> Self {
        Self {
            old: Some(text.to_string()),
            new: None,
        }
    }
}

/// Diff view mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffViewMode {
    Unified,
    SideBySide,
}

/// DiffView component.
pub struct DiffView {
    pub lines: Vec<DiffLine>,
    pub mode: DiffViewMode,
}

impl DiffView {
    pub fn new(lines: Vec<DiffLine>) -> Self {
        Self {
            lines,
            mode: DiffViewMode::Unified,
        }
    }

    pub fn mode(mut self, mode: DiffViewMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn render(&self) -> String {
        match self.mode {
            DiffViewMode::Unified => self.render_unified(),
            DiffViewMode::SideBySide => self.render_side_by_side(),
        }
    }

    fn render_unified(&self) -> String {
        self.lines
            .iter()
            .map(|l| match (&l.old, &l.new) {
                (Some(o), Some(n)) if o == n => format!("  {}", n),
                (Some(o), Some(n)) => format!("- {}\n+ {}", o, n),
                (Some(o), None) => format!("- {}", o),
                (None, Some(n)) => format!("+ {}", n),
                (None, None) => String::new(),
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn render_side_by_side(&self) -> String {
        self.lines
            .iter()
            .map(|l| {
                let left = l.old.clone().unwrap_or_default();
                let right = l.new.clone().unwrap_or_default();
                format!("{:<32} | {}", left, right)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl crate::reconciler::paint::Paint for DiffView {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let red = crate::core::types::parse_color(Some("red".to_string()));
        let green = crate::core::types::parse_color(Some("green".to_string()));
        let white = crate::core::types::parse_color(Some("white".to_string()));
        let mut cy = y;
        for line in &self.lines {
            if cy >= clip.y2 {
                break;
            }
            match (&line.old, &line.new) {
                (Some(o), Some(n)) if o == n => {
                    let text = format!("  {}", n);
                    crate::reconciler::renderer::paint_text_with_bg(
                        buffer,
                        x,
                        cy,
                        width,
                        &text,
                        white,
                        crate::core::types::DEFAULT_COLOR,
                        crate::core::types::Attr::NONE,
                        crate::core::types::DEFAULT_COLOR,
                        clip,
                    );
                }
                (Some(o), Some(n)) => {
                    let text = format!("- {}", o);
                    crate::reconciler::renderer::paint_text_with_bg(
                        buffer,
                        x,
                        cy,
                        width,
                        &text,
                        red,
                        crate::core::types::DEFAULT_COLOR,
                        crate::core::types::Attr::NONE,
                        crate::core::types::DEFAULT_COLOR,
                        clip,
                    );
                    cy += 1;
                    if cy < clip.y2 {
                        let text = format!("+ {}", n);
                        crate::reconciler::renderer::paint_text_with_bg(
                            buffer,
                            x,
                            cy,
                            width,
                            &text,
                            green,
                            crate::core::types::DEFAULT_COLOR,
                            crate::core::types::Attr::NONE,
                            crate::core::types::DEFAULT_COLOR,
                            clip,
                        );
                    }
                }
                (Some(o), None) => {
                    let text = format!("- {}", o);
                    crate::reconciler::renderer::paint_text_with_bg(
                        buffer,
                        x,
                        cy,
                        width,
                        &text,
                        red,
                        crate::core::types::DEFAULT_COLOR,
                        crate::core::types::Attr::NONE,
                        crate::core::types::DEFAULT_COLOR,
                        clip,
                    );
                }
                (None, Some(n)) => {
                    let text = format!("+ {}", n);
                    crate::reconciler::renderer::paint_text_with_bg(
                        buffer,
                        x,
                        cy,
                        width,
                        &text,
                        green,
                        crate::core::types::DEFAULT_COLOR,
                        crate::core::types::Attr::NONE,
                        crate::core::types::DEFAULT_COLOR,
                        clip,
                    );
                }
                (None, None) => {}
            }
            cy += 1;
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        let mut h = 0;
        for line in &self.lines {
            match (&line.old, &line.new) {
                (Some(_), Some(n)) if line.old.as_ref() == Some(n) => h += 1,
                (Some(_), Some(_)) => h += 2,
                _ => h += 1,
            }
        }
        h.max(1)
    }
}
