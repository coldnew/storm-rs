//! Welcome component.

/// Welcome/empty-home component.
pub struct Welcome {
    pub title: String,
    pub subtitle: String,
    pub cta: Option<String>,
}

impl Welcome {
    pub fn new(title: &str, subtitle: &str) -> Self {
        Self {
            title: title.to_string(),
            subtitle: subtitle.to_string(),
            cta: None,
        }
    }

    pub fn cta(mut self, cta: &str) -> Self {
        self.cta = Some(cta.to_string());
        self
    }

    pub fn render(&self) -> String {
        match &self.cta {
            Some(cta) => format!("{}\n{}\n[{}]", self.title, self.subtitle, cta),
            None => format!("{}\n{}", self.title, self.subtitle),
        }
    }
}

impl crate::reconciler::paint::Paint for Welcome {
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
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y + 1,
            width,
            &self.subtitle,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        if let Some(ref cta) = self.cta {
            let cta_text = format!("[{}]", cta);
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                y + 2,
                width,
                &cta_text,
                crate::core::types::parse_color(Some("green".to_string())),
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::BOLD,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        if self.cta.is_some() {
            3
        } else {
            2
        }
    }
}
