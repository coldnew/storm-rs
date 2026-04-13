//! Spacer component - flexible empty space.

/// Spacer component for adding flexible space in layouts.
pub struct Spacer {
    pub width: Option<usize>,
    pub height: Option<usize>,
    pub flex_grow: f32,
}

impl Spacer {
    pub fn new() -> Self {
        Self {
            width: None,
            height: None,
            flex_grow: 1.0,
        }
    }

    pub fn with_width(mut self, width: usize) -> Self {
        self.width = Some(width);
        self
    }

    pub fn with_height(mut self, height: usize) -> Self {
        self.height = Some(height);
        self
    }

    pub fn with_flex_grow(mut self, grow: f32) -> Self {
        self.flex_grow = grow;
        self
    }

    pub fn render(&self) -> String {
        let mut output = String::new();
        if let Some(h) = self.height {
            for _ in 0..h {
                output.push('\n');
            }
        }
        output
    }
}

impl Default for Spacer {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::reconciler::paint::Paint for Spacer {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spacer_height() {
        let spacer = Spacer::new().with_height(3);
        let rendered = spacer.render();
        assert_eq!(rendered.chars().filter(|&c| c == '\n').count(), 3);
    }
}
