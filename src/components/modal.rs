//! Modal component - overlay dialog.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, BorderStyle, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{
    paint_box_full, paint_text_with_bg, BorderDimFlags, BorderSideFlags, ClipRect,
};

/// Modal component for overlay dialogs.
pub struct Modal {
    pub title: String,
    pub content: String,
    pub width: usize,
    pub height: usize,
    pub show_close: bool,
    pub is_open: bool,
}

impl Modal {
    pub fn new(title: &str, content: &str) -> Self {
        Self {
            title: title.to_string(),
            content: content.to_string(),
            width: 40,
            height: 10,
            show_close: true,
            is_open: true,
        }
    }

    pub fn with_size(mut self, width: usize, height: usize) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn with_close(mut self, show: bool) -> Self {
        self.show_close = show;
        self
    }

    pub fn open(mut self) -> Self {
        self.is_open = true;
        self
    }

    pub fn close(mut self) -> Self {
        self.is_open = false;
        self
    }

    pub fn render(&self) -> String {
        if !self.is_open {
            return String::new();
        }
        let mut lines = Vec::new();
        let top = format!("┌{}┐", "─".repeat(self.width - 2));
        lines.push(top);
        let title_bar = format!("│ {:^width$} │", self.title, width = self.width - 4);
        lines.push(title_bar);
        let sep = format!("├{}┤", "─".repeat(self.width - 2));
        lines.push(sep);
        for line in self.content.lines().take(self.height - 4) {
            let padded = format!("│ {:<width$} │", line, width = self.width - 4);
            lines.push(padded);
        }
        let remaining = self.height - 4 - self.content.lines().count().max(1);
        for _ in 0..remaining {
            lines.push(format!("│ {:<width$} │", "", width = self.width - 4));
        }
        let close_label = if self.show_close { " [✕] Close " } else { "" };
        let bottom = format!(
            "└{}{}┘",
            "─".repeat(self.width - 2 - close_label.len()),
            close_label
        );
        lines.push(bottom);
        lines.join("\n")
    }
}

impl Paint for Modal {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        if !self.is_open {
            return;
        }
        let border_fg = parse_color(Some("cyan".to_string()));
        let h = self.natural_height(width);
        paint_box_full(
            buffer,
            x,
            y,
            width,
            h,
            Some(BorderStyle::Double),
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
        let inner_x = x + 2;
        let inner_w = width.saturating_sub(4);
        let mut cy = y + 2;
        for line in self.content.lines() {
            if cy >= clip.y2 || cy >= y + h - 1 {
                break;
            }
            paint_text_with_bg(
                buffer,
                inner_x,
                cy,
                inner_w,
                line,
                DEFAULT_COLOR,
                DEFAULT_COLOR,
                Attr::NONE,
                DEFAULT_COLOR,
                clip,
            );
            cy += 1;
        }
        if self.show_close && y + h - 1 < clip.y2 {
            let close_text = "[✕] Close";
            paint_text_with_bg(
                buffer,
                x + width - close_text.len() - 2,
                y + h - 1,
                close_text.len(),
                close_text,
                border_fg,
                DEFAULT_COLOR,
                Attr::NONE,
                DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        if !self.is_open {
            0
        } else {
            self.height.min(self.content.lines().count() + 4)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_modal_render() {
        let modal = Modal::new("Confirm", "Are you sure?").with_size(30, 8);

        let rendered = modal.render();
        assert!(rendered.contains("Confirm"));
        assert!(rendered.contains("Are you sure?"));
        assert!(rendered.contains("┌"));
        assert!(rendered.contains("┘"));
    }

    #[test]
    fn test_modal_closed() {
        let modal = Modal::new("Test", "Content").close();
        assert!(modal.render().is_empty());
    }
}
