//! MarkdownViewer component.

use super::markdown::Markdown;

/// Scrollable markdown viewer.
pub struct MarkdownViewer {
    pub markdown: Markdown,
    pub scroll_offset: usize,
    pub height: Option<usize>,
    pub width: Option<usize>,
    pub show_line_numbers: bool,
}

impl MarkdownViewer {
    pub fn new(source: &str) -> Self {
        Self {
            markdown: Markdown::new(source),
            scroll_offset: 0,
            height: None,
            width: None,
            show_line_numbers: false,
        }
    }

    pub fn scroll_offset(mut self, offset: usize) -> Self {
        self.scroll_offset = offset;
        self
    }

    pub fn height(mut self, height: usize) -> Self {
        self.height = Some(height);
        self
    }

    pub fn width(mut self, width: usize) -> Self {
        self.width = Some(width.max(1));
        self
    }

    pub fn show_line_numbers(mut self, show: bool) -> Self {
        self.show_line_numbers = show;
        self
    }

    pub fn scroll_by(mut self, delta: isize) -> Self {
        if delta.is_negative() {
            self.scroll_offset = self.scroll_offset.saturating_sub(delta.unsigned_abs());
        } else {
            self.scroll_offset = self.scroll_offset.saturating_add(delta as usize);
        }
        self
    }

    fn prepare_lines(&self) -> Vec<String> {
        let rendered = self.markdown.render();
        let source_lines: Vec<String> = rendered.lines().map(|s| s.to_string()).collect();

        let mut lines = if let Some(width) = self.width {
            wrap_lines(&source_lines, width)
        } else {
            source_lines
        };

        if self.show_line_numbers {
            lines = lines
                .into_iter()
                .enumerate()
                .map(|(idx, line)| format!("{:>4} | {}", idx + 1, line))
                .collect();
        }

        lines
    }

    pub fn render(&self) -> String {
        let lines = self.prepare_lines();
        if lines.is_empty() {
            return String::new();
        }

        let start = self.scroll_offset.min(lines.len());
        let end = match self.height {
            Some(h) => (start + h).min(lines.len()),
            None => lines.len(),
        };

        lines[start..end].join("\n")
    }
}

impl crate::reconciler::paint::Paint for MarkdownViewer {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let lines = self.prepare_lines();
        let start = self.scroll_offset.min(lines.len());
        let end = match self.height {
            Some(h) => (start + h).min(lines.len()),
            None => lines.len(),
        };
        for (i, line) in lines[start..end].iter().enumerate() {
            let cy = y + i;
            if cy >= clip.y2 {
                break;
            }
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

    fn natural_height(&self, _width: usize) -> usize {
        let lines = self.prepare_lines();
        let start = self.scroll_offset.min(lines.len());
        let end = match self.height {
            Some(h) => (start + h).min(lines.len()),
            None => lines.len(),
        };
        end - start
    }
}

fn wrap_lines(lines: &[String], width: usize) -> Vec<String> {
    let mut out = Vec::new();
    for line in lines {
        if line.chars().count() <= width {
            out.push(line.clone());
            continue;
        }

        let mut current = String::new();
        let mut current_width = 0usize;
        for ch in line.chars() {
            current.push(ch);
            current_width += 1;
            if current_width >= width {
                out.push(current.clone());
                current.clear();
                current_width = 0;
            }
        }
        if !current.is_empty() {
            out.push(current);
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_markdown_viewer_height_and_scroll() {
        let text = "# Title\nLine 1\nLine 2\nLine 3";
        let viewer = MarkdownViewer::new(text).height(2).scroll_offset(1);
        let out = viewer.render();
        assert_eq!(out.lines().count(), 2);
    }

    #[test]
    fn test_markdown_viewer_line_numbers() {
        let viewer = MarkdownViewer::new("A\nB").show_line_numbers(true);
        let out = viewer.render();
        assert!(out.contains("1 |"));
        assert!(out.contains("2 |"));
    }

    #[test]
    fn test_markdown_viewer_wrap() {
        let viewer = MarkdownViewer::new("abcdefghij").width(4);
        let out = viewer.render();
        assert!(out.lines().count() >= 3);
    }
}
