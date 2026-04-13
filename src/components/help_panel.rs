//! HelpPanel component.

/// Help panel for keyboard shortcuts/help text.
pub struct HelpPanel {
    pub title: String,
    pub entries: Vec<(String, String)>,
}

impl HelpPanel {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            entries: Vec::new(),
        }
    }

    pub fn with_entry(mut self, key: &str, description: &str) -> Self {
        self.entries
            .push((key.to_string(), description.to_string()));
        self
    }

    pub fn render(&self) -> String {
        let mut lines = vec![self.title.clone()];
        for (key, desc) in &self.entries {
            lines.push(format!("  {:<12} {}", key, desc));
        }
        lines.join("\n")
    }
}

impl crate::reconciler::paint::Paint for HelpPanel {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let title_fg = crate::core::types::parse_color(Some("cyan".to_string()));
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            width,
            &self.title,
            title_fg,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::BOLD,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        for (i, (key, desc)) in self.entries.iter().enumerate() {
            let cy = y + 1 + i;
            if cy >= clip.y2 {
                break;
            }
            let key_fg = crate::core::types::parse_color(Some("yellow".to_string()));
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x + 2,
                cy,
                12,
                key,
                key_fg,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x + 15,
                cy,
                width.saturating_sub(15),
                desc,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        1 + self.entries.len()
    }
}
