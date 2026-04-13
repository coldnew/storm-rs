//! Web renderer for browser-based rendering (stub).

/// Web renderer options.
#[derive(Debug, Clone)]
pub struct WebRendererOptions {
    pub width: usize,
    pub height: usize,
    pub font_size: usize,
}

impl Default for WebRendererOptions {
    fn default() -> Self {
        Self {
            width: 80,
            height: 24,
            font_size: 14,
        }
    }
}

/// Web renderer for browser-based terminal output.
pub struct WebRenderer {
    pub options: WebRendererOptions,
    pub output: String,
}

impl WebRenderer {
    pub fn new(options: WebRendererOptions) -> Self {
        Self {
            options,
            output: String::new(),
        }
    }

    pub fn write(&mut self, data: &str) {
        self.output.push_str(data);
    }

    pub fn render_html(&self) -> String {
        format!("<pre>{}</pre>", html_escape(&self.output))
    }
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_web_renderer_html() {
        let mut r = WebRenderer::new(WebRendererOptions::default());
        r.write("hello <world>");
        let html = r.render_html();
        assert!(html.contains("&lt;world&gt;"));
    }
}
