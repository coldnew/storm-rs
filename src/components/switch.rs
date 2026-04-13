//! Switch component - toggle switch.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, DEFAULT_COLOR};
use crate::reconciler::paint::{paint_labeled_indicator, Paint};

/// Switch component.
pub struct Switch {
    pub label: String,
    pub is_on: bool,
    pub is_focused: bool,
    pub is_disabled: bool,
}

impl Switch {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            is_on: false,
            is_focused: false,
            is_disabled: false,
        }
    }

    pub fn on(mut self, on: bool) -> Self {
        self.is_on = on;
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
            self.is_on = !self.is_on;
        }
    }

    pub fn render(&self) -> String {
        let mut parts = Vec::new();

        if self.is_focused {
            parts.push("\x1b[7m".to_string());
        }

        let switch = if self.is_on {
            "\x1b[32m[████] \x1b[0m"
        } else {
            "[    ]"
        };

        parts.push(format!("{} {}", switch, self.label));

        if self.is_focused {
            parts.push("\x1b[0m".to_string());
        }

        parts.concat()
    }
}

impl Paint for Switch {
    fn paint(
        &self,
        buffer: &mut ScreenBuffer,
        x: usize,
        y: usize,
        _width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let fg = if self.is_disabled {
            parse_color(Some("gray".to_string()))
        } else {
            parse_color(Some("white".to_string()))
        };
        let indicator = if self.is_on { "◉" } else { "○" };
        paint_labeled_indicator(
            buffer,
            x,
            y,
            indicator,
            &self.label,
            fg,
            DEFAULT_COLOR,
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
    fn test_switch_basic() {
        let sw = Switch::new("Dark mode");
        assert!(!sw.is_on);
        let rendered = sw.render();
        assert!(rendered.contains("[    ]"));
    }

    #[test]
    fn test_switch_toggle() {
        let mut sw = Switch::new("Dark mode");
        sw.toggle();
        assert!(sw.is_on);
        let rendered = sw.render();
        assert!(rendered.contains("[████]"));
    }

    #[test]
    fn test_switch_disabled() {
        let mut sw = Switch::new("Locked").disabled(true);
        sw.toggle();
        assert!(!sw.is_on);
    }

    #[test]
    fn test_switch_paint() {
        let sw = Switch::new("Test").on(true);
        let mut buf = ScreenBuffer::new(20, 1);
        let clip = crate::reconciler::renderer::ClipRect::full(20, 1);
        sw.paint(&mut buf, 0, 0, 20, &clip);
        assert_ne!(buf.get_code(0, 0), 0u32);
    }
}
