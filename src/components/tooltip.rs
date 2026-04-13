//! Tooltip component.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{paint_text_with_bg, ClipRect};

/// Tooltip popup component.
pub struct Tooltip {
    pub target: String,
    pub content: String,
}

impl Tooltip {
    pub fn new(target: &str, content: &str) -> Self {
        Self {
            target: target.to_string(),
            content: content.to_string(),
        }
    }

    pub fn render(&self) -> String {
        format!("{}\n\x1b[2m[ {} ]\x1b[0m", self.target, self.content)
    }
}

impl Paint for Tooltip {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        paint_text_with_bg(
            buffer,
            x,
            y,
            width,
            &self.target,
            DEFAULT_COLOR,
            DEFAULT_COLOR,
            Attr::NONE,
            DEFAULT_COLOR,
            clip,
        );
        if y + 1 < clip.y2 {
            let dim_fg = parse_color(Some("gray".to_string()));
            let tip = format!("[ {} ]", self.content);
            paint_text_with_bg(
                buffer,
                x,
                y + 1,
                width.min(tip.len()),
                &tip,
                dim_fg,
                DEFAULT_COLOR,
                Attr::DIM,
                DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        2
    }
}
