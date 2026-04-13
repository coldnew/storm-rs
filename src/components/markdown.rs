//! Markdown component.

/// Lightweight markdown renderer for terminal output.
pub struct Markdown {
    pub source: String,
}

impl Markdown {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.to_string(),
        }
    }

    pub fn render(&self) -> String {
        self.source
            .lines()
            .map(|line| {
                if let Some(rest) = line.strip_prefix("### ") {
                    format!("\x1b[1m{}\x1b[0m", rest)
                } else if let Some(rest) = line.strip_prefix("## ") {
                    format!("\x1b[1m{}\x1b[0m", rest)
                } else if let Some(rest) = line.strip_prefix("# ") {
                    format!("\x1b[1m{}\x1b[0m", rest)
                } else if let Some(rest) = line.strip_prefix("- ") {
                    format!("\u{2022} {}", rest)
                } else {
                    line.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl crate::reconciler::paint::Paint for Markdown {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        for (i, line) in self.source.lines().enumerate() {
            let cy = y + i;
            if cy >= clip.y2 {
                break;
            }
            if let Some(rest) = line.strip_prefix("# ") {
                let fg = crate::core::types::parse_color(Some("cyan".to_string()));
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    x,
                    cy,
                    width,
                    rest,
                    fg,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::BOLD,
                    crate::core::types::DEFAULT_COLOR,
                    clip,
                );
            } else if let Some(rest) = line.strip_prefix("## ") {
                let fg = crate::core::types::parse_color(Some("blue".to_string()));
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    x,
                    cy,
                    width,
                    rest,
                    fg,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::BOLD,
                    crate::core::types::DEFAULT_COLOR,
                    clip,
                );
            } else if let Some(rest) = line.strip_prefix("### ") {
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    x,
                    cy,
                    width,
                    rest,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::BOLD,
                    crate::core::types::DEFAULT_COLOR,
                    clip,
                );
            } else if let Some(rest) = line.strip_prefix("- ") {
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    x,
                    cy,
                    2,
                    "\u{2022} ",
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::NONE,
                    crate::core::types::DEFAULT_COLOR,
                    clip,
                );
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    x + 2,
                    cy,
                    width.saturating_sub(2),
                    rest,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::NONE,
                    crate::core::types::DEFAULT_COLOR,
                    clip,
                );
            } else {
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    x,
                    cy,
                    width,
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
        self.source.lines().count().max(1)
    }
}
