//! Link component.

/// Link component for hyperlink-like text.
pub struct Link {
    pub label: String,
    pub href: String,
    pub is_focused: bool,
    pub visited: bool,
    pub external: bool,
    pub show_href: bool,
}

impl Link {
    pub fn new(label: &str, href: &str) -> Self {
        Self {
            label: label.to_string(),
            href: href.to_string(),
            is_focused: false,
            visited: false,
            external: false,
            show_href: true,
        }
    }

    pub fn focused(mut self, focused: bool) -> Self {
        self.is_focused = focused;
        self
    }

    pub fn visited(mut self, visited: bool) -> Self {
        self.visited = visited;
        self
    }

    pub fn external(mut self, external: bool) -> Self {
        self.external = external;
        self
    }

    pub fn show_href(mut self, show_href: bool) -> Self {
        self.show_href = show_href;
        self
    }

    pub fn render(&self) -> String {
        let style = if self.is_focused {
            "\x1b[4;7m"
        } else if self.visited {
            "\x1b[2;4m"
        } else {
            "\x1b[4m"
        };
        let suffix = if self.external { " ↗" } else { "" };
        let label = format!("{}{}{}", style, self.label, suffix);

        if self.is_focused {
            if self.show_href {
                format!("{}\x1b[0m ({})", label, self.href)
            } else {
                format!("{}\x1b[0m", label)
            }
        } else {
            if self.show_href {
                format!("{}\x1b[0m ({})", label, self.href)
            } else {
                format!("{}\x1b[0m", label)
            }
        }
    }
}

impl crate::reconciler::paint::Paint for Link {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let fg = if self.is_focused {
            crate::core::types::parse_color(Some("cyan".to_string()))
        } else if self.visited {
            crate::core::types::parse_color(Some("magenta".to_string()))
        } else {
            crate::core::types::parse_color(Some("blue".to_string()))
        };
        let attrs = if self.is_focused {
            crate::core::types::Attr::UNDERLINE | crate::core::types::Attr::BOLD
        } else {
            crate::core::types::Attr::UNDERLINE
        };
        let suffix = if self.external { " \u{2197}" } else { "" };
        let display = format!("{}{}", self.label, suffix);
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            width,
            &display,
            fg,
            crate::core::types::DEFAULT_COLOR,
            attrs,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        if self.show_href && !self.href.is_empty() {
            let label_w = display.len();
            let href_text = format!("({})", self.href);
            if label_w + 1 < width {
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    x + label_w + 1,
                    y,
                    width.saturating_sub(label_w + 1),
                    &href_text,
                    crate::core::types::parse_color(Some("gray".to_string())),
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::DIM,
                    crate::core::types::DEFAULT_COLOR,
                    clip,
                );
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
    fn test_link_render() {
        let link = Link::new("Storm", "https://storm.dev");
        let rendered = link.render();
        assert!(rendered.contains("Storm"));
        assert!(rendered.contains("https://storm.dev"));
    }

    #[test]
    fn test_link_external_and_hidden_href() {
        let link = Link::new("Docs", "https://example.com")
            .external(true)
            .show_href(false);
        let rendered = link.render();
        assert!(rendered.contains("Docs"));
        assert!(rendered.contains("↗"));
        assert!(!rendered.contains("https://example.com"));
    }
}
