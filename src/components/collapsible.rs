//! Collapsible component.

/// Collapsible content block.
pub struct Collapsible {
    pub title: String,
    pub content: String,
    pub is_open: bool,
}

impl Collapsible {
    pub fn new(title: &str, content: &str) -> Self {
        Self {
            title: title.to_string(),
            content: content.to_string(),
            is_open: false,
        }
    }

    pub fn open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn render(&self) -> String {
        if self.is_open {
            format!("[-] {}\n{}", self.title, self.content)
        } else {
            format!("[+] {}", self.title)
        }
    }
}

impl crate::reconciler::paint::Paint for Collapsible {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let indicator = if self.is_open { "[-]" } else { "[+]" };
        let indicator_fg = crate::core::types::parse_color(Some("yellow".to_string()));
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            4,
            indicator,
            indicator_fg,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::BOLD,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x + 4,
            y,
            width.saturating_sub(4),
            &self.title,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::BOLD,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        if self.is_open {
            let content_lines: Vec<&str> = self.content.split('\n').collect();
            for (i, line) in content_lines.iter().enumerate() {
                if y + 1 + i >= clip.y2 {
                    break;
                }
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    x + 2,
                    y + 1 + i,
                    width.saturating_sub(2),
                    line,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::NONE,
                    crate::core::types::DEFAULT_COLOR,
                    clip,
                );
            }
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        if self.is_open {
            1 + self.content.split('\n').count()
        } else {
            1
        }
    }
}
