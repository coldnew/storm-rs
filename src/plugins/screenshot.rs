//! Screenshot Plugin — capture the current screen as SVG.
//!
//! Listens for Ctrl+Shift+S and writes the current render output to
//! an SVG file. Files are named with timestamps and saved to a
//! configurable output directory.

use super::{PluginContext, PluginResult, StormPlugin};
use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

pub struct ScreenshotPlugin {
    output_dir: PathBuf,
    prefix: String,
    font_size: usize,
    font_family: String,
    background_color: String,
    padding: usize,
    last_output: String,
    screen_width: usize,
    screen_height: usize,
    on_capture: Option<Box<dyn Fn(&str) + Send + Sync>>,
}

impl ScreenshotPlugin {
    pub fn new() -> Self {
        Self {
            output_dir: PathBuf::from("."),
            prefix: "storm-screenshot".to_string(),
            font_size: 14,
            font_family: "Menlo, Monaco, monospace".to_string(),
            background_color: "#0B0E14".to_string(),
            padding: 16,
            last_output: String::new(),
            screen_width: 80,
            screen_height: 24,
            on_capture: None,
        }
    }

    pub fn with_output_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.output_dir = dir.into();
        self
    }

    pub fn with_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = prefix.into();
        self
    }

    pub fn with_font_size(mut self, size: usize) -> Self {
        self.font_size = size;
        self
    }

    pub fn with_background_color(mut self, color: impl Into<String>) -> Self {
        self.background_color = color.into();
        self
    }

    pub fn with_on_capture(mut self, f: Box<dyn Fn(&str) + Send + Sync>) -> Self {
        self.on_capture = Some(f);
        self
    }

    fn is_screenshot_key(key: &str) -> bool {
        key == "ctrl+shift+S" || key == "Ctrl+Shift+S"
    }

    fn capture(&self) -> Result<PathBuf, String> {
        let svg = self.render_to_svg();
        fs::create_dir_all(&self.output_dir).map_err(|e| e.to_string())?;

        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let file_name = format!("{}-{}.svg", self.prefix, timestamp);
        let file_path = self.output_dir.join(&file_name);

        fs::write(&file_path, &svg).map_err(|e| e.to_string())?;

        if let Some(ref on_capture) = self.on_capture {
            on_capture(file_path.to_str().unwrap_or(""));
        }

        Ok(file_path)
    }

    fn render_to_svg(&self) -> String {
        let char_width_px = self.font_size as f64 * 0.6;
        let line_height = self.font_size as f64 * 1.2;
        let svg_width = self.screen_width as f64 * char_width_px + self.padding as f64 * 2.0;
        let svg_height = self.screen_height as f64 * line_height + self.padding as f64 * 2.0;

        let mut parts = Vec::new();

        parts.push(format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{svg_width}\" height=\"{svg_height}\" viewBox=\"0 0 {svg_width} {svg_height}\">"
        ));

        parts.push(format!(
            "<rect width=\"{svg_width}\" height=\"{svg_height}\" fill=\"{}\" />",
            escape_xml(&self.background_color)
        ));

        let lines: Vec<&str> = self.last_output.lines().collect();
        for (row, line) in lines.iter().enumerate() {
            if row >= self.screen_height {
                break;
            }
            let y =
                self.padding as f64 + (row + 1) as f64 * line_height - self.font_size as f64 * 0.2;
            let text = strip_ansi_escapes(line);
            if !text.is_empty() {
                parts.push(format!(
                    "<text x=\"{}\" y=\"{y}\" font-family=\"{}\" font-size=\"{}\" fill=\"#D4D4D4\">{}</text>",
                    self.padding,
                    escape_xml(&self.font_family),
                    self.font_size,
                    escape_xml(&text)
                ));
            }
        }

        parts.push("</svg>".to_string());
        parts.join("\n")
    }
}

impl Default for ScreenshotPlugin {
    fn default() -> Self {
        Self::new()
    }
}

fn strip_ansi_escapes(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                while let Some(&c) = chars.peek() {
                    chars.next();
                    if c.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            result.push(ch);
        }
    }
    result
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

impl StormPlugin for ScreenshotPlugin {
    fn name(&self) -> &str {
        "screenshot"
    }

    fn on_activate(&mut self, ctx: &PluginContext) {
        self.screen_width = ctx.width;
        self.screen_height = ctx.height;
    }

    fn on_deactivate(&mut self, _ctx: &PluginContext) {
        self.last_output.clear();
    }

    fn on_key(&mut self, key: &str) -> PluginResult {
        if Self::is_screenshot_key(key) {
            match self.capture() {
                Ok(_) => PluginResult::Handled,
                Err(e) => PluginResult::Error(e),
            }
        } else {
            PluginResult::PassThrough
        }
    }

    fn on_render(&mut self, output: &mut String) -> PluginResult {
        self.last_output = output.clone();
        PluginResult::PassThrough
    }

    fn on_resize(&mut self, width: usize, height: usize) {
        self.screen_width = width;
        self.screen_height = height;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn ctx() -> PluginContext {
        PluginContext {
            width: 80,
            height: 24,
            theme_name: "default".to_string(),
            config: HashMap::new(),
        }
    }

    #[test]
    fn test_name() {
        let plugin = ScreenshotPlugin::new();
        assert_eq!(plugin.name(), "screenshot");
    }

    #[test]
    fn test_screenshot_key_detection() {
        assert!(ScreenshotPlugin::is_screenshot_key("ctrl+shift+S"));
        assert!(ScreenshotPlugin::is_screenshot_key("Ctrl+Shift+S"));
        assert!(!ScreenshotPlugin::is_screenshot_key("s"));
    }

    #[test]
    fn test_passthrough_on_other_keys() {
        let mut plugin = ScreenshotPlugin::new();
        plugin.on_activate(&ctx());
        assert_eq!(plugin.on_key("a"), PluginResult::PassThrough);
    }

    #[test]
    fn test_resize_updates_dimensions() {
        let mut plugin = ScreenshotPlugin::new();
        plugin.on_activate(&ctx());
        plugin.on_resize(120, 40);
        assert_eq!(plugin.screen_width, 120);
        assert_eq!(plugin.screen_height, 40);
    }

    #[test]
    fn test_stores_render_output() {
        let mut plugin = ScreenshotPlugin::new();
        plugin.on_activate(&ctx());
        let mut output = String::from("hello world");
        plugin.on_render(&mut output);
        assert_eq!(plugin.last_output, "hello world");
    }

    #[test]
    fn test_builder_pattern() {
        let plugin = ScreenshotPlugin::new()
            .with_output_dir("/tmp/screenshots")
            .with_prefix("test")
            .with_font_size(18);
        assert_eq!(plugin.prefix, "test");
        assert_eq!(plugin.font_size, 18);
        assert_eq!(plugin.output_dir, PathBuf::from("/tmp/screenshots"));
    }

    #[test]
    fn test_escape_xml() {
        assert_eq!(escape_xml("a<b&c>d"), "a&lt;b&amp;c&gt;d");
        assert_eq!(escape_xml("\"hello\""), "&quot;hello&quot;");
    }

    #[test]
    fn test_strip_ansi() {
        assert_eq!(strip_ansi_escapes("\x1b[31mhello\x1b[0m"), "hello");
        assert_eq!(strip_ansi_escapes("plain text"), "plain text");
    }

    #[test]
    fn test_svg_generation() {
        let mut plugin = ScreenshotPlugin::new();
        plugin.on_activate(&ctx());
        plugin.screen_width = 10;
        plugin.screen_height = 2;
        plugin.last_output = "line1\nline2".to_string();

        let svg = plugin.render_to_svg();
        assert!(svg.contains("<svg"));
        assert!(svg.contains("#0B0E14"));
        assert!(svg.contains("line1"));
        assert!(svg.contains("line2"));
    }

    #[test]
    fn test_deactivate_clears_output() {
        let mut plugin = ScreenshotPlugin::new();
        plugin.on_activate(&ctx());
        let mut output = String::from("content");
        plugin.on_render(&mut output);
        plugin.on_deactivate(&ctx());
        assert!(plugin.last_output.is_empty());
    }
}
