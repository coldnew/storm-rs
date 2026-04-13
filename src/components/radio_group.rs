//! RadioGroup component.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{paint_text_with_bg, ClipRect};

/// Radio group component.
pub struct RadioGroup {
    pub options: Vec<String>,
    pub selected: usize,
}

impl RadioGroup {
    pub fn new(options: Vec<String>) -> Self {
        Self {
            options,
            selected: 0,
        }
    }

    pub fn selected(mut self, index: usize) -> Self {
        if index < self.options.len() {
            self.selected = index;
        }
        self
    }

    pub fn render(&self) -> String {
        self.options
            .iter()
            .enumerate()
            .map(|(i, item)| {
                if i == self.selected {
                    format!("(x) {}", item)
                } else {
                    format!("( ) {}", item)
                }
            })
            .collect::<Vec<_>>()
            .join("  ")
    }
}

impl Paint for RadioGroup {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let fg = parse_color(Some("cyan".to_string()));
        let mut cx = x;
        for (i, option) in self.options.iter().enumerate() {
            let indicator = if i == self.selected { "◉ " } else { "○ " };
            let opt_fg = if i == self.selected {
                fg
            } else {
                DEFAULT_COLOR
            };
            paint_text_with_bg(
                buffer,
                cx,
                y,
                2,
                indicator,
                opt_fg,
                DEFAULT_COLOR,
                Attr::NONE,
                DEFAULT_COLOR,
                clip,
            );
            cx += 2;
            paint_text_with_bg(
                buffer,
                cx,
                y,
                option.len(),
                option,
                opt_fg,
                DEFAULT_COLOR,
                Attr::NONE,
                DEFAULT_COLOR,
                clip,
            );
            cx += option.len() + 2;
            if cx >= x + width {
                cx = x;
            }
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_radio_group_render() {
        let r = RadioGroup::new(vec!["A".to_string(), "B".to_string()]).selected(1);
        let out = r.render();
        assert!(out.contains("( ) A"));
        assert!(out.contains("(x) B"));
    }
}
