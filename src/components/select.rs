//! Select component - dropdown selection list.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, BorderStyle, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{
    paint_box_full, paint_text_with_bg, BorderDimFlags, BorderSideFlags, ClipRect,
};

pub struct Select {
    pub options: Vec<String>,
    pub selected: Option<usize>,
    pub is_open: bool,
    pub cursor: usize,
    pub max_visible: usize,
    pub scroll_offset: usize,
}

impl Select {
    pub fn new(options: Vec<String>) -> Self {
        Self {
            options,
            selected: None,
            is_open: false,
            cursor: 0,
            max_visible: 10,
            scroll_offset: 0,
        }
    }

    pub fn with_selected(mut self, index: usize) -> Self {
        if index < self.options.len() {
            self.selected = Some(index);
            self.cursor = index;
        }
        self
    }

    pub fn with_max_visible(mut self, count: usize) -> Self {
        self.max_visible = count;
        self
    }

    pub fn open(&mut self) {
        self.is_open = true;
    }

    pub fn close(&mut self) {
        self.is_open = false;
    }

    pub fn toggle(&mut self) {
        self.is_open = !self.is_open;
    }

    pub fn move_up(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            if self.cursor < self.scroll_offset {
                self.scroll_offset = self.cursor;
            }
        }
    }

    pub fn move_down(&mut self) {
        if self.cursor < self.options.len().saturating_sub(1) {
            self.cursor += 1;
            let visible_end = self.scroll_offset + self.max_visible;
            if self.cursor >= visible_end {
                self.scroll_offset = self.cursor - self.max_visible + 1;
            }
        }
    }

    pub fn select(&mut self) {
        if self.cursor < self.options.len() {
            self.selected = Some(self.cursor);
            self.is_open = false;
        }
    }

    pub fn selected_value(&self) -> Option<&str> {
        self.selected.map(|i| self.options[i].as_str())
    }

    pub fn option_count(&self) -> usize {
        self.options.len()
    }

    pub fn render(&self) -> String {
        let mut lines = Vec::new();

        if !self.is_open {
            let display = self.selected_value().unwrap_or("Select...");
            lines.push(format!("[{}] ▼", display));
        } else {
            let end = (self.scroll_offset + self.max_visible).min(self.options.len());
            for i in self.scroll_offset..end {
                let is_selected = self.cursor == i;
                let is_current = self.selected == Some(i);
                let marker = if is_selected { "▸ " } else { "  " };
                let check = if is_current { " ✓" } else { "" };
                let line = format!("{}{}{}", marker, self.options[i], check);
                if is_selected {
                    lines.push(format!("\x1b[7m{}\x1b[0m", line));
                } else {
                    lines.push(line);
                }
            }
        }

        lines.join("\n")
    }
}

impl Paint for Select {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let border_fg = parse_color(Some("gray".to_string()));
        let selected_fg = parse_color(Some("cyan".to_string()));

        if !self.is_open {
            let display = self.selected_value().unwrap_or("Select...");
            paint_box_full(
                buffer,
                x,
                y,
                width,
                1,
                Some(BorderStyle::Round),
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
            let indicator = " ▼";
            paint_text_with_bg(
                buffer,
                x + width - 3,
                y,
                2,
                indicator,
                selected_fg,
                DEFAULT_COLOR,
                Attr::NONE,
                DEFAULT_COLOR,
                clip,
            );
            paint_text_with_bg(
                buffer,
                x + 1,
                y,
                width - 4,
                display,
                DEFAULT_COLOR,
                DEFAULT_COLOR,
                Attr::NONE,
                DEFAULT_COLOR,
                clip,
            );
        } else {
            let end = (self.scroll_offset + self.max_visible).min(self.options.len());
            let visible_count = end - self.scroll_offset;
            paint_box_full(
                buffer,
                x,
                y,
                width,
                visible_count + 2,
                Some(BorderStyle::Round),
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
            let mut cy = y + 1;
            for i in self.scroll_offset..end {
                let is_cursor = self.cursor == i;
                let is_current = self.selected == Some(i);
                let fg = if is_cursor {
                    selected_fg
                } else {
                    DEFAULT_COLOR
                };
                let attrs = if is_cursor { Attr::BOLD } else { Attr::NONE };
                let marker = if is_cursor { "▸ " } else { "  " };
                paint_text_with_bg(
                    buffer,
                    x + 1,
                    cy,
                    2,
                    marker,
                    fg,
                    DEFAULT_COLOR,
                    attrs,
                    DEFAULT_COLOR,
                    clip,
                );
                paint_text_with_bg(
                    buffer,
                    x + 3,
                    cy,
                    width - 5,
                    &self.options[i],
                    fg,
                    DEFAULT_COLOR,
                    attrs,
                    DEFAULT_COLOR,
                    clip,
                );
                if is_current {
                    paint_text_with_bg(
                        buffer,
                        x + width - 3,
                        cy,
                        2,
                        " ✓",
                        fg,
                        DEFAULT_COLOR,
                        attrs,
                        DEFAULT_COLOR,
                        clip,
                    );
                }
                cy += 1;
            }
        }
    }

    fn natural_height(&self, width: usize) -> usize {
        if !self.is_open {
            1
        } else {
            let end = (self.scroll_offset + self.max_visible).min(self.options.len());
            end - self.scroll_offset + 2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_select_basic() {
        let select = Select::new(vec!["A".to_string(), "B".to_string(), "C".to_string()]);
        assert_eq!(select.option_count(), 3);
        assert!(select.selected_value().is_none());
    }

    #[test]
    fn test_select_navigation() {
        let mut select = Select::new(vec!["A".to_string(), "B".to_string(), "C".to_string()]);
        select.open();
        select.move_down();
        select.move_down();
        select.select();

        assert_eq!(select.selected_value(), Some("C"));
        assert!(!select.is_open);
    }

    #[test]
    fn test_select_with_initial() {
        let select = Select::new(vec!["A".to_string(), "B".to_string()]).with_selected(1);
        assert_eq!(select.selected_value(), Some("B"));
    }

    #[test]
    fn test_select_scroll() {
        let options: Vec<String> = (0..20).map(|i| format!("Option {}", i)).collect();
        let mut select = Select::new(options).with_max_visible(5);
        select.open();

        for _ in 0..10 {
            select.move_down();
        }
        assert_eq!(select.cursor, 10);
        assert!(select.scroll_offset > 0);
    }
}
