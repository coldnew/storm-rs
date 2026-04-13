//! KeyboardHelp component.

/// Keyboard shortcut help component.
pub struct KeyboardHelp {
    pub title: String,
    pub entries: Vec<(String, String)>,
}

impl KeyboardHelp {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            entries: Vec::new(),
        }
    }

    pub fn with_entry(mut self, keys: &str, action: &str) -> Self {
        self.entries.push((keys.to_string(), action.to_string()));
        self
    }

    pub fn render(&self) -> String {
        let mut out = vec![self.title.clone()];
        for (keys, action) in &self.entries {
            out.push(format!("  {:<14} {}", keys, action));
        }
        out.join("\n")
    }
}

impl crate::reconciler::paint::Paint for KeyboardHelp {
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
        for (i, (keys, action)) in self.entries.iter().enumerate() {
            let cy = y + 1 + i;
            if cy >= clip.y2 {
                break;
            }
            let key_fg = crate::core::types::parse_color(Some("yellow".to_string()));
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x + 2,
                cy,
                14,
                keys,
                key_fg,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x + 17,
                cy,
                width.saturating_sub(17),
                action,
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
