//! Accordion component.

/// Accordion section.
#[derive(Debug, Clone)]
pub struct AccordionSection {
    pub title: String,
    pub content: String,
}

impl AccordionSection {
    pub fn new(title: &str, content: &str) -> Self {
        Self {
            title: title.to_string(),
            content: content.to_string(),
        }
    }
}

/// Accordion component.
pub struct Accordion {
    pub sections: Vec<AccordionSection>,
    pub open: Option<usize>,
}

impl Accordion {
    pub fn new() -> Self {
        Self {
            sections: Vec::new(),
            open: None,
        }
    }

    pub fn with_section(mut self, section: AccordionSection) -> Self {
        self.sections.push(section);
        self
    }

    pub fn open(mut self, index: usize) -> Self {
        if index < self.sections.len() {
            self.open = Some(index);
        }
        self
    }

    pub fn render(&self) -> String {
        let mut out = Vec::new();
        for (i, s) in self.sections.iter().enumerate() {
            let is_open = self.open == Some(i);
            out.push(format!(
                "{} {}",
                if is_open { "[-]" } else { "[+]" },
                s.title
            ));
            if is_open {
                out.push(format!("    {}", s.content));
            }
        }
        out.join("\n")
    }
}

impl Default for Accordion {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::reconciler::paint::Paint for Accordion {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let mut row = 0;
        for (i, s) in self.sections.iter().enumerate() {
            let is_open = self.open == Some(i);
            let cy = y + row;
            let indicator = if is_open { "\u{25BC}" } else { "\u{25B6}" };
            let fg = if is_open {
                crate::core::types::parse_color(Some("cyan".to_string()))
            } else {
                crate::core::types::DEFAULT_COLOR
            };
            let header = format!("{} {}", indicator, s.title);
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                cy,
                width,
                &header,
                fg,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::BOLD,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            row += 1;

            if is_open {
                let content_cy = y + row;
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    x + 2,
                    content_cy,
                    width.saturating_sub(2),
                    &s.content,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::NONE,
                    crate::core::types::DEFAULT_COLOR,
                    clip,
                );
                row += 1;
            }
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        let mut h = 0;
        for (i, s) in self.sections.iter().enumerate() {
            h += 1;
            if self.open == Some(i) {
                let _ = s;
                h += 1;
            }
        }
        h
    }
}
