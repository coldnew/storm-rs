//! Newline component.

/// Explicit newline component.
pub struct Newline;

impl Newline {
    pub fn new() -> Self {
        Self
    }

    pub fn render(&self) -> &'static str {
        "\n"
    }
}

impl Default for Newline {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::reconciler::paint::Paint for Newline {
    fn paint(
        &self,
        _buffer: &mut crate::core::buffer::ScreenBuffer,
        _x: usize,
        _y: usize,
        _width: usize,
        _clip: &crate::reconciler::renderer::ClipRect,
    ) {
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}
