//! DefinitionList component.

/// Definition list component.
pub struct DefinitionList {
    pub entries: Vec<(String, String)>,
}

impl DefinitionList {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn with_entry(mut self, term: &str, definition: &str) -> Self {
        self.entries
            .push((term.to_string(), definition.to_string()));
        self
    }

    pub fn render(&self) -> String {
        self.entries
            .iter()
            .map(|(term, def)| format!("{} : {}", term, def))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl Default for DefinitionList {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::reconciler::paint::Paint for DefinitionList {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        for (i, (term, def)) in self.entries.iter().enumerate() {
            let cy = y + i;
            if cy >= clip.y2 {
                break;
            }
            let term_fg = crate::core::types::parse_color(Some("cyan".to_string()));
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                cy,
                term.len(),
                term,
                term_fg,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::BOLD,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            let sep = " : ";
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x + term.len(),
                cy,
                sep.len(),
                sep,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            let def_x = x + term.len() + sep.len();
            let def_w = width.saturating_sub(term.len() + sep.len());
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                def_x,
                cy,
                def_w,
                def,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        self.entries.len()
    }
}
