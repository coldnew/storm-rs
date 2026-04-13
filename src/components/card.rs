//! Card component.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, BorderStyle, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{
    paint_box_full, paint_text_with_bg, BorderDimFlags, BorderSideFlags, ClipRect,
};

/// Card container with title and body.
pub struct Card {
    pub title: String,
    pub body: String,
    pub width: usize,
}

impl Card {
    pub fn new(title: &str, body: &str) -> Self {
        Self {
            title: title.to_string(),
            body: body.to_string(),
            width: 32,
        }
    }

    pub fn width(mut self, width: usize) -> Self {
        self.width = width.max(8);
        self
    }

    pub fn render(&self) -> String {
        let top = format!("\u{250C}{}\u{2510}", "\u{2500}".repeat(self.width));
        let title = format!(
            "\u{2502} {:<width$} \u{2502}",
            self.title,
            width = self.width
        );
        let sep = format!("\u{251C}{}\u{2524}", "\u{2500}".repeat(self.width));
        let body = format!(
            "\u{2502} {:<width$} \u{2502}",
            self.body,
            width = self.width
        );
        let bottom = format!("\u{2514}{}\u{2518}", "\u{2500}".repeat(self.width));
        [top, title, sep, body, bottom].join("\n")
    }
}

impl Paint for Card {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let border_fg = parse_color(Some("blue".to_string()));
        paint_box_full(
            buffer,
            x,
            y,
            width,
            4,
            Some(BorderStyle::Round),
            border_fg,
            DEFAULT_COLOR,
            Some(&self.title),
            clip,
            &BorderSideFlags::all(),
            &BorderDimFlags::none(),
            false,
            None,
            DEFAULT_COLOR,
        );
        let inner_x = x + 1;
        let inner_w = width.saturating_sub(2);
        let fg = DEFAULT_COLOR;
        paint_text_with_bg(
            buffer,
            inner_x,
            y + 2,
            inner_w,
            &self.body,
            fg,
            DEFAULT_COLOR,
            Attr::NONE,
            DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        4
    }
}
