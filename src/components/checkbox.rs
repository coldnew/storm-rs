//! Checkbox component - toggle checkbox.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, DEFAULT_COLOR};
use crate::reconciler::paint::{paint_labeled_indicator, Paint};
use crate::reconciler::renderer::ClipRect;

/// Checkbox component.
pub struct Checkbox {
    pub label: String,
    pub is_checked: bool,
    pub is_focused: bool,
    pub is_disabled: bool,
}

impl Checkbox {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            is_checked: false,
            is_focused: false,
            is_disabled: false,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.is_checked = checked;
        self
    }

    pub fn focused(mut self, focused: bool) -> Self {
        self.is_focused = focused;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    pub fn toggle(&mut self) {
        if !self.is_disabled {
            self.is_checked = !self.is_checked;
        }
    }

    pub fn render(&self) -> String {
        let mut parts = Vec::new();

        if self.is_focused {
            parts.push("\x1b[7m".to_string());
        }

        if self.is_disabled {
            parts.push("\x1b[2m".to_string());
        }

        let box_char = if self.is_checked { "☑" } else { "☐" };
        parts.push(format!("{} {}", box_char, self.label));

        if self.is_disabled || self.is_focused {
            parts.push("\x1b[0m".to_string());
        }

        parts.concat()
    }
}

impl Paint for Checkbox {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let fg = if self.is_disabled {
            parse_color(Some("gray".to_string()))
        } else {
            parse_color(Some("white".to_string()))
        };
        let bg = DEFAULT_COLOR;
        let indicator = if self.is_checked { "☑" } else { "☐" };
        paint_labeled_indicator(
            buffer,
            x,
            y,
            indicator,
            &self.label,
            fg,
            bg,
            self.is_focused,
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
    fn test_checkbox_basic() {
        let cb = Checkbox::new("Enable feature");
        assert!(!cb.is_checked);
        let rendered = cb.render();
        assert!(rendered.contains("☐ Enable feature"));
    }

    #[test]
    fn test_checkbox_toggle() {
        let mut cb = Checkbox::new("Option");
        cb.toggle();
        assert!(cb.is_checked);

        let rendered = cb.render();
        assert!(rendered.contains("☑"));
    }

    #[test]
    fn test_checkbox_disabled() {
        let mut cb = Checkbox::new("Locked").disabled(true);
        cb.toggle();
        assert!(!cb.is_checked);
    }

    #[test]
    fn test_checkbox_paint_to_buffer() {
        let cb = Checkbox::new("Test").checked(true);
        let mut buf = ScreenBuffer::new(20, 1);
        let clip = ClipRect::full(20, 1);
        cb.paint(&mut buf, 0, 0, 20, &clip);
        assert_ne!(buf.get_code(0, 0), 0u32);
    }
}
