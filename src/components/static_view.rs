//! Static component.

/// Static output region that appends immutable lines.
pub struct Static {
    pub lines: Vec<String>,
    pub max_lines: Option<usize>,
}

impl Static {
    pub fn new() -> Self {
        Self {
            lines: Vec::new(),
            max_lines: None,
        }
    }

    pub fn with_line(mut self, line: &str) -> Self {
        self.lines.push(line.to_string());
        self
    }

    pub fn max_lines(mut self, max_lines: usize) -> Self {
        self.max_lines = Some(max_lines.max(1));
        self
    }

    pub fn render(&self) -> String {
        let lines = if let Some(max) = self.max_lines {
            let len = self.lines.len();
            self.lines[len.saturating_sub(max)..].to_vec()
        } else {
            self.lines.clone()
        };
        lines.join("\n")
    }
}

impl Default for Static {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::reconciler::paint::Paint for Static {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let lines = if let Some(max) = self.max_lines {
            let len = self.lines.len();
            self.lines[len.saturating_sub(max)..].to_vec()
        } else {
            self.lines.clone()
        };
        for (i, line) in lines.iter().enumerate() {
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
        if let Some(max) = self.max_lines {
            self.lines.len().min(max)
        } else {
            self.lines.len()
        }
    }
}
