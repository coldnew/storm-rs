//! Pretty component.

use serde::Serialize;

/// Pretty renderer for JSON-like data.
pub struct Pretty {
    pub value: String,
}

impl Pretty {
    pub fn from_json_str(value: &str) -> Self {
        if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(value) {
            Self {
                value: serde_json::to_string_pretty(&parsed).unwrap_or_else(|_| value.to_string()),
            }
        } else {
            Self {
                value: value.to_string(),
            }
        }
    }

    pub fn from_serialize<T: Serialize>(value: &T) -> Self {
        Self {
            value: serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".to_string()),
        }
    }

    pub fn render(&self) -> String {
        self.value.clone()
    }
}

impl crate::reconciler::paint::Paint for Pretty {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            width,
            &self.value,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, width: usize) -> usize {
        if width == 0 || self.value.is_empty() {
            return 1;
        }
        self.value
            .split('\n')
            .map(|line| {
                let lw = crate::core::unicode::string_width(line);
                if lw == 0 {
                    1
                } else {
                    (lw + width - 1) / width
                }
            })
            .sum::<usize>()
            .max(1)
    }
}
