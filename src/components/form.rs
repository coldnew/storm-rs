//! Form component.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{paint_text_with_bg, ClipRect};

/// Form field definition.
#[derive(Debug, Clone)]
pub struct FormField {
    pub label: String,
    pub value: String,
    pub placeholder: String,
}

impl FormField {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            value: String::new(),
            placeholder: String::new(),
        }
    }

    pub fn with_value(mut self, value: &str) -> Self {
        self.value = value.to_string();
        self
    }

    pub fn with_placeholder(mut self, placeholder: &str) -> Self {
        self.placeholder = placeholder.to_string();
        self
    }
}

/// Form component.
pub struct Form {
    pub fields: Vec<FormField>,
}

impl Form {
    pub fn new() -> Self {
        Self { fields: Vec::new() }
    }

    pub fn with_field(mut self, field: FormField) -> Self {
        self.fields.push(field);
        self
    }

    pub fn render(&self) -> String {
        self.fields
            .iter()
            .map(|f| {
                let value = if f.value.is_empty() {
                    f.placeholder.as_str()
                } else {
                    f.value.as_str()
                };
                format!("{} : [{}]", f.label, value)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl Default for Form {
    fn default() -> Self {
        Self::new()
    }
}

impl Paint for Form {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let label_fg = parse_color(Some("cyan".to_string()));
        let value_fg = DEFAULT_COLOR;
        let placeholder_fg = parse_color(Some("gray".to_string()));
        for (i, field) in self.fields.iter().enumerate() {
            let row = y + i * 2;
            paint_text_with_bg(
                buffer,
                x,
                row,
                width,
                &field.label,
                label_fg,
                DEFAULT_COLOR,
                Attr::BOLD,
                DEFAULT_COLOR,
                clip,
            );
            let value = if field.value.is_empty() {
                &field.placeholder
            } else {
                &field.value
            };
            let fg = if field.value.is_empty() {
                placeholder_fg
            } else {
                value_fg
            };
            paint_text_with_bg(
                buffer,
                x,
                row + 1,
                width,
                value,
                fg,
                DEFAULT_COLOR,
                Attr::NONE,
                DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        self.fields.len() * 2
    }
}
