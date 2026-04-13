//! Kbd component.

/// Kbd component for keyboard key hints.
pub struct Kbd {
    pub value: String,
}

impl Kbd {
    pub fn new(value: &str) -> Self {
        Self {
            value: value.to_string(),
        }
    }

    pub fn render(&self) -> String {
        format!("[{}]", self.value)
    }
}

impl crate::reconciler::paint::Paint for Kbd {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let border_fg = crate::core::types::parse_color(Some("gray".to_string()));
        crate::reconciler::renderer::paint_box_full(
            buffer,
            x,
            y,
            width,
            1,
            Some(crate::core::types::BorderStyle::Single),
            border_fg,
            crate::core::types::DEFAULT_COLOR,
            None,
            clip,
            &crate::reconciler::renderer::BorderSideFlags::all(),
            &crate::reconciler::renderer::BorderDimFlags::none(),
            false,
            None,
            crate::core::types::DEFAULT_COLOR,
        );
        let inner_x = x + 1;
        let inner_w = width.saturating_sub(2);
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            inner_x,
            y,
            inner_w,
            &self.value,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::BOLD,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kbd_render() {
        assert_eq!(Kbd::new("Ctrl+C").render(), "[Ctrl+C]");
    }
}
