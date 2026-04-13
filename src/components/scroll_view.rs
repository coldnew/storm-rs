//! ScrollView component - scrollable container.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, BorderStyle, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{
    intersect_clip, paint_box_full, paint_scrollbar, BorderDimFlags, BorderSideFlags, ClipRect,
};

pub struct ScrollView {
    pub width: usize,
    pub height: usize,
    pub scroll_offset: usize,
    pub content_height: usize,
    pub show_scrollbar: bool,
    pub stick_to_bottom: bool,
}

impl ScrollView {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            scroll_offset: 0,
            content_height: 0,
            show_scrollbar: true,
            stick_to_bottom: false,
        }
    }

    pub fn with_content_height(mut self, height: usize) -> Self {
        self.content_height = height;
        self
    }

    pub fn with_scrollbar(mut self, show: bool) -> Self {
        self.show_scrollbar = show;
        self
    }

    pub fn with_stick_to_bottom(mut self, stick: bool) -> Self {
        self.stick_to_bottom = stick;
        self
    }

    pub fn scroll_up(&mut self, amount: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(amount);
    }

    pub fn scroll_down(&mut self, amount: usize) {
        let max_offset = self.content_height.saturating_sub(self.height);
        self.scroll_offset = (self.scroll_offset + amount).min(max_offset);
    }

    pub fn page_up(&mut self) {
        self.scroll_up(self.height.saturating_sub(1));
    }

    pub fn page_down(&mut self) {
        self.scroll_down(self.height.saturating_sub(1));
    }

    pub fn scroll_to_top(&mut self) {
        self.scroll_offset = 0;
    }

    pub fn scroll_to_bottom(&mut self) {
        self.scroll_offset = self.content_height.saturating_sub(self.height);
    }

    pub fn can_scroll_up(&self) -> bool {
        self.scroll_offset > 0
    }

    pub fn can_scroll_down(&self) -> bool {
        self.scroll_offset < self.content_height.saturating_sub(self.height)
    }

    pub fn scroll_percentage(&self) -> f32 {
        let max = self.content_height.saturating_sub(self.height);
        if max == 0 {
            0.0
        } else {
            self.scroll_offset as f32 / max as f32
        }
    }

    pub fn clamp_scroll(&mut self) {
        let max_offset = self.content_height.saturating_sub(self.height);
        if self.stick_to_bottom {
            self.scroll_offset = max_offset;
        } else {
            self.scroll_offset = self.scroll_offset.min(max_offset);
        }
    }

    pub fn render_scrollbar(&self) -> String {
        if !self.show_scrollbar {
            return String::new();
        }

        let max_offset = self.content_height.saturating_sub(self.height);
        if max_offset == 0 {
            return String::new();
        }

        let bar_height = self.height;
        let thumb_size = (bar_height * bar_height / self.content_height).max(1);
        let thumb_pos = (self.scroll_offset * (bar_height - thumb_size) / max_offset)
            .min(bar_height - thumb_size);

        let mut parts = Vec::new();
        for i in 0..bar_height {
            if i >= thumb_pos && i < thumb_pos + thumb_size {
                parts.push("█");
            } else {
                parts.push("░");
            }
        }

        parts.concat()
    }
}

impl Paint for ScrollView {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let border_fg = parse_color(Some("gray".to_string()));

        paint_box_full(
            buffer,
            x,
            y,
            width,
            self.height + 2,
            Some(BorderStyle::Single),
            border_fg,
            DEFAULT_COLOR,
            None,
            clip,
            &BorderSideFlags::all(),
            &BorderDimFlags::none(),
            false,
            None,
            DEFAULT_COLOR,
        );

        let inner_x = x + 1;
        let inner_y = y + 1;
        let inner_w = width.saturating_sub(2);
        let inner_h = self.height;

        let viewport_clip = intersect_clip(
            clip,
            &ClipRect {
                x1: inner_x,
                y1: inner_y,
                x2: inner_x + inner_w,
                y2: inner_y + inner_h,
            },
        );

        if !viewport_clip.is_empty() {
            let clamped_top = self
                .scroll_offset
                .min(self.content_height.saturating_sub(self.height));

            if self.content_height > 0 && clamped_top < self.content_height {
                let visible_start = clamped_top;
                let visible_end = (clamped_top + inner_h).min(self.content_height);
                let mut cy = inner_y;
                for _line_idx in visible_start..visible_end {
                    if cy >= viewport_clip.y2 {
                        break;
                    }
                    cy += 1;
                }
            }
        }

        if self.show_scrollbar && self.content_height > self.height {
            let sb_x = x + width - 2;
            paint_scrollbar(
                buffer,
                sb_x,
                inner_y,
                inner_h,
                self.scroll_offset,
                self.content_height,
                &viewport_clip,
                DEFAULT_COLOR,
                DEFAULT_COLOR,
                DEFAULT_COLOR,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        self.height + 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scroll_view_basic() {
        let sv = ScrollView::new(80, 10).with_content_height(30);
        assert!(sv.can_scroll_down());
        assert!(!sv.can_scroll_up());

        let mut sv = sv;
        sv.scroll_down(5);
        assert!(sv.can_scroll_up());
        assert_eq!(sv.scroll_offset, 5);
    }

    #[test]
    fn test_scroll_bounds() {
        let mut sv = ScrollView::new(80, 10).with_content_height(30);
        sv.scroll_down(100);
        assert_eq!(sv.scroll_offset, 20); // max = 30 - 10

        sv.scroll_to_top();
        assert_eq!(sv.scroll_offset, 0);
    }

    #[test]
    fn test_scroll_percentage() {
        let sv = ScrollView::new(80, 10).with_content_height(30);
        let mut sv = sv;
        sv.scroll_down(10);
        assert!((sv.scroll_percentage() - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_scrollbar_render() {
        let sv = ScrollView::new(80, 10).with_content_height(30);
        let scrollbar = sv.render_scrollbar();
        assert!(!scrollbar.is_empty());
        assert_eq!(scrollbar.chars().count(), 10);
    }

    #[test]
    fn test_clamp_scroll() {
        let mut sv = ScrollView::new(80, 10).with_content_height(30);
        sv.scroll_offset = 100;
        sv.clamp_scroll();
        assert_eq!(sv.scroll_offset, 20);
    }

    #[test]
    fn test_stick_to_bottom() {
        let mut sv = ScrollView::new(80, 10)
            .with_content_height(30)
            .with_stick_to_bottom(true);
        sv.clamp_scroll();
        assert_eq!(sv.scroll_offset, 20);
    }

    #[test]
    fn test_scroll_view_paint() {
        let sv = ScrollView::new(20, 5).with_content_height(20);
        let mut buf = ScreenBuffer::new(20, 8);
        let clip = ClipRect::full(20, 8);
        sv.paint(&mut buf, 0, 0, 20, &clip);
        assert_ne!(buf.get_code(0, 0), 0u32);
    }
}
