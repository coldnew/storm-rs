//! SSR / string rendering — renders a component tree to string output.
//!
//! Adapted from TS `render-to-string.ts`: provides `RenderToStringOptions`,
//! `RenderToStringResult`, and `render_to_string()` for headless rendering
//! without a terminal.

use crate::core::ansi::{full_sgr, RESET};
use crate::core::buffer::ScreenBuffer;
use crate::core::diff::{DiffRenderer, LinkRange};
use crate::core::render_context::RenderContext;
use crate::core::types::{Attr, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;

/// Options for `render_to_string`.
#[derive(Debug, Clone)]
pub struct RenderToStringOptions {
    pub width: usize,
    pub height: usize,
    pub columns: Option<usize>,
    pub rows: Option<usize>,
}

impl Default for RenderToStringOptions {
    fn default() -> Self {
        Self {
            width: 80,
            height: 24,
            columns: None,
            rows: None,
        }
    }
}

impl RenderToStringOptions {
    pub fn effective_width(&self) -> usize {
        self.columns.unwrap_or(self.width)
    }

    pub fn effective_height(&self) -> usize {
        self.rows.unwrap_or(self.height)
    }
}

/// Result of `render_to_string`.
#[derive(Debug, Clone)]
pub struct RenderToStringResult {
    /// Plain text output with ANSI escape codes stripped.
    pub output: String,
    /// Output with ANSI escape codes for styled rendering.
    pub styled_output: String,
    /// Plain text split into individual lines.
    pub lines: Vec<String>,
}

/// Render a component tree to a string (no terminal needed).
///
/// This is the Rust equivalent of TS `renderToString()`.
/// It creates a ScreenBuffer, paints all components, runs diff rendering,
/// and returns both plain and styled output.
pub fn render_to_string<P: Paint>(
    components: &[&P],
    options: &RenderToStringOptions,
) -> RenderToStringResult {
    let width = options.effective_width();
    let height = options.effective_height();

    let mut buffer = ScreenBuffer::new(width, height);
    let clip = crate::reconciler::renderer::ClipRect::full(width, height);
    let mut y_offset = 0;

    for comp in components {
        let natural = comp.natural_height(width);
        let item_height = if natural > 0 { natural } else { 1 };
        if y_offset < height {
            comp.paint(&mut buffer, 0, y_offset, width, &clip);
            y_offset += item_height;
        }
    }

    let plain_lines = buffer_to_plain_lines(&buffer);
    let styled_lines = buffer_to_styled_lines(&buffer);

    let trimmed_plain = trim_trailing_empty_lines(&plain_lines);
    let trimmed_styled = trim_trailing_empty_lines(&styled_lines);

    RenderToStringResult {
        output: trimmed_plain.join("\n"),
        styled_output: trimmed_styled.join("\n"),
        lines: trimmed_plain,
    }
}

/// Render components using the full diff pipeline (matches TS more closely).
pub fn render_to_string_with_diff<P: Paint>(
    components: &[&P],
    options: &RenderToStringOptions,
) -> RenderToStringResult {
    let width = options.effective_width();
    let height = options.effective_height();

    let mut buffer = ScreenBuffer::new(width, height);
    let clip = crate::reconciler::renderer::ClipRect::full(width, height);
    let mut y_offset = 0;

    for comp in components {
        let natural = comp.natural_height(width);
        let item_height = if natural > 0 { natural } else { 1 };
        if y_offset < height {
            comp.paint(&mut buffer, 0, y_offset, width, &clip);
            y_offset += item_height;
        }
    }

    let mut diff = DiffRenderer::new(width, height);
    let ctx = RenderContext::new(width, height);
    let links: Vec<LinkRange> = Vec::new();
    let diff_result = diff.render(&buffer, &links, Some(&ctx));

    let styled_output = diff_result.output;
    let plain_output = strip_ansi(&styled_output);

    let lines: Vec<String> = plain_output.lines().map(|l| l.to_string()).collect();

    RenderToStringResult {
        output: plain_output,
        styled_output,
        lines,
    }
}

/// Convert a ScreenBuffer to plain text lines (no ANSI codes).
fn buffer_to_plain_lines(buffer: &ScreenBuffer) -> Vec<String> {
    let mut lines = Vec::with_capacity(buffer.height);
    for y in 0..buffer.height {
        let mut line = String::new();
        for x in 0..buffer.width {
            let ch = buffer.get_char(x, y);
            if ch == '\0' {
                continue;
            }
            line.push(ch);
        }
        let trimmed = line.trim_end().to_string();
        lines.push(trimmed);
    }
    lines
}

/// Convert a ScreenBuffer to styled text lines (with ANSI escape codes).
fn buffer_to_styled_lines(buffer: &ScreenBuffer) -> Vec<String> {
    let mut lines = Vec::with_capacity(buffer.height);

    for y in 0..buffer.height {
        let mut last_non_default: isize = -1;
        for x in (0..buffer.width).rev() {
            let ch = buffer.get_char(x, y);
            let fg = buffer.get_fg(x, y);
            let bg = buffer.get_bg(x, y);
            let attrs = buffer.get_attrs(x, y);
            if ch != ' ' || fg != DEFAULT_COLOR || bg != DEFAULT_COLOR || attrs != Attr::NONE {
                last_non_default = x as isize;
                break;
            }
        }

        if last_non_default < 0 {
            lines.push(String::new());
            continue;
        }

        let mut line = String::new();
        let mut cur_fg = DEFAULT_COLOR;
        let mut cur_bg = DEFAULT_COLOR;
        let mut cur_attrs = Attr::NONE as u8;

        for x in 0..=last_non_default as usize {
            let c_fg = buffer.get_fg(x, y);
            let c_bg = buffer.get_bg(x, y);
            let c_attrs = buffer.get_attrs(x, y);

            if c_fg != cur_fg || c_bg != cur_bg || c_attrs != cur_attrs {
                line.push_str(&full_sgr(c_fg, c_bg, c_attrs, DEFAULT_COLOR));
                cur_fg = c_fg;
                cur_bg = c_bg;
                cur_attrs = c_attrs;
            }

            let ch = buffer.get_char(x, y);
            if ch != '\0' {
                line.push(ch);
            }
        }

        if cur_fg != DEFAULT_COLOR || cur_bg != DEFAULT_COLOR || cur_attrs != Attr::NONE {
            line.push_str(RESET);
        }

        lines.push(line);
    }

    lines
}

/// Remove trailing empty strings from an array of lines.
fn trim_trailing_empty_lines(lines: &[String]) -> Vec<String> {
    let mut end = lines.len();
    while end > 0 && lines[end - 1].is_empty() {
        end -= 1;
    }
    lines[..end].to_vec()
}

/// Strip ANSI escape codes from a string.
fn strip_ansi(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\x1b' && i + 1 < chars.len() && chars[i + 1] == '[' {
            i += 2;
            while i < chars.len() && !chars[i].is_ascii_alphabetic() {
                i += 1;
            }
            if i < chars.len() {
                i += 1;
            }
        } else {
            result.push(chars[i]);
            i += 1;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::text_component::TextComponent;

    #[test]
    fn test_render_to_string_empty() {
        let options = RenderToStringOptions::default();
        let result = render_to_string::<TextComponent>(&[], &options);
        assert!(result.output.is_empty() || result.lines.is_empty());
    }

    #[test]
    fn test_render_to_string_with_text() {
        let text = TextComponent::new("Hello, Storm!");
        let options = RenderToStringOptions::default();
        let result = render_to_string(&[&text], &options);
        assert!(!result.output.is_empty() || !result.lines.is_empty());
    }

    #[test]
    fn test_render_to_string_options_aliases() {
        let options = RenderToStringOptions {
            columns: Some(100),
            rows: Some(40),
            ..Default::default()
        };
        assert_eq!(options.effective_width(), 100);
        assert_eq!(options.effective_height(), 40);
    }

    #[test]
    fn test_render_to_string_options_defaults() {
        let options = RenderToStringOptions {
            width: 120,
            height: 50,
            ..Default::default()
        };
        assert_eq!(options.effective_width(), 120);
        assert_eq!(options.effective_height(), 50);
    }

    #[test]
    fn test_strip_ansi() {
        let input = "\x1b[31mHello\x1b[0m World";
        assert_eq!(strip_ansi(input), "Hello World");
    }

    #[test]
    fn test_trim_trailing_empty_lines() {
        let lines = vec!["hello".to_string(), "".to_string(), "".to_string()];
        let trimmed = trim_trailing_empty_lines(&lines);
        assert_eq!(trimmed, vec!["hello".to_string()]);
    }

    #[test]
    fn test_render_to_string_with_diff() {
        let text = TextComponent::new("Test");
        let options = RenderToStringOptions::default();
        let result = render_to_string_with_diff(&[&text], &options);
        assert!(!result.lines.is_empty() || !result.output.is_empty());
    }
}
