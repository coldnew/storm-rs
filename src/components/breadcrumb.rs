//! Breadcrumb component.

/// Breadcrumb component for path navigation.
pub struct Breadcrumb {
    pub items: Vec<String>,
    pub separator: String,
}

impl Breadcrumb {
    pub fn new(items: Vec<String>) -> Self {
        Self {
            items,
            separator: " > ".to_string(),
        }
    }

    pub fn with_separator(mut self, separator: &str) -> Self {
        self.separator = separator.to_string();
        self
    }

    pub fn render(&self) -> String {
        self.items.join(&self.separator)
    }
}

impl crate::reconciler::paint::Paint for Breadcrumb {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let mut cx = x;
        for (i, item) in self.items.iter().enumerate() {
            if i > 0 {
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    cx,
                    y,
                    self.separator.len(),
                    &self.separator,
                    crate::core::types::parse_color(Some("gray".to_string())),
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::DIM,
                    crate::core::types::DEFAULT_COLOR,
                    clip,
                );
                cx += self.separator.len();
            }
            let is_last = i == self.items.len() - 1;
            let fg = if is_last {
                crate::core::types::DEFAULT_COLOR
            } else {
                crate::core::types::parse_color(Some("blue".to_string()))
            };
            let attrs = if is_last {
                crate::core::types::Attr::BOLD
            } else {
                crate::core::types::Attr::NONE
            };
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                cx,
                y,
                item.len(),
                item,
                fg,
                crate::core::types::DEFAULT_COLOR,
                attrs,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            cx += item.len();
            if cx >= x + width {
                break;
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
    fn test_breadcrumb_render() {
        let b = Breadcrumb::new(vec![
            "Home".to_string(),
            "Docs".to_string(),
            "API".to_string(),
        ]);
        assert_eq!(b.render(), "Home > Docs > API");
    }
}
