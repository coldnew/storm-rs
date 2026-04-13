//! Overlay component.

/// Overlay component for layering content on top of base content.
pub struct Overlay {
    pub base: String,
    pub layer: String,
    pub dim_background: bool,
}

impl Overlay {
    pub fn new(base: &str, layer: &str) -> Self {
        Self {
            base: base.to_string(),
            layer: layer.to_string(),
            dim_background: true,
        }
    }

    pub fn dim_background(mut self, dim: bool) -> Self {
        self.dim_background = dim;
        self
    }

    pub fn render(&self) -> String {
        let base = if self.dim_background {
            format!("\x1b[2m{}\x1b[0m", self.base)
        } else {
            self.base.clone()
        };
        format!("{}\n{}", base, self.layer)
    }
}

impl crate::reconciler::paint::Paint for Overlay {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let base_fg = if self.dim_background {
            crate::core::types::parse_color(Some("gray".to_string()))
        } else {
            crate::core::types::DEFAULT_COLOR
        };
        let base_attrs = if self.dim_background {
            crate::core::types::Attr::DIM
        } else {
            crate::core::types::Attr::NONE
        };
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            width,
            &self.base,
            base_fg,
            crate::core::types::DEFAULT_COLOR,
            base_attrs,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y + 1,
            width,
            &self.layer,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        2
    }
}
