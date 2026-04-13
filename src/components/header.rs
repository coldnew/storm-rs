//! Header component.

/// Header component for top page/title bars.
pub struct Header {
    pub title: String,
    pub subtitle: Option<String>,
}

impl Header {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            subtitle: None,
        }
    }

    pub fn subtitle(mut self, subtitle: &str) -> Self {
        self.subtitle = Some(subtitle.to_string());
        self
    }

    pub fn render(&self) -> String {
        match &self.subtitle {
            Some(sub) => format!("{}\n{}", self.title, sub),
            None => self.title.clone(),
        }
    }
}

impl crate::reconciler::paint::Paint for Header {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            width,
            &self.title,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::BOLD,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        crate::reconciler::renderer::paint_hline(
            buffer,
            y,
            x,
            x + width - 1,
            '─',
            crate::core::types::parse_color(Some("gray".to_string())),
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}
