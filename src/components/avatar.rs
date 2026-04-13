//! Avatar component.

/// Avatar component.
pub struct Avatar {
    pub initials: String,
}

impl Avatar {
    pub fn new(initials: &str) -> Self {
        Self {
            initials: initials.to_string(),
        }
    }

    pub fn render(&self) -> String {
        format!("({})", self.initials)
    }
}

impl crate::reconciler::paint::Paint for Avatar {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        _width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let fg = crate::core::types::parse_color(Some("cyan".to_string()));
        let bg = crate::core::types::DEFAULT_COLOR;
        let iw = self.initials.len();
        let total_w = iw + 4;

        let top_row = format!(" \u{256D}{}\u{256E}", "\u{2500}".repeat(iw + 2));
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            total_w,
            &top_row,
            fg,
            bg,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );

        let mid_row = format!("\u{2502} {} \u{2502}", self.initials);
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y + 1,
            total_w,
            &mid_row,
            fg,
            bg,
            crate::core::types::Attr::BOLD,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );

        let bot_row = format!(" \u{2570}{}\u{256F}", "\u{2500}".repeat(iw + 2));
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y + 2,
            total_w,
            &bot_row,
            fg,
            bg,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_avatar_render() {
        assert_eq!(Avatar::new("TS").render(), "(TS)");
    }
}
