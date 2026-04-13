//! Status Bar Plugin — persistent status bar with customizable segments.
//!
//! Registers an on_render hook that paints a status bar to the bottom
//! (or top) row of the render output. Segments can display time, memory
//! usage, FPS, or custom text.

use super::{PluginContext, PluginResult, StormPlugin};
use std::time::SystemTime;

#[derive(Debug, Clone)]
pub enum StatusBarSegment {
    Time { format_12h: bool },
    Memory,
    Fps,
    Text { value: String },
    Custom { label: String },
}

impl StatusBarSegment {
    pub fn time() -> Self {
        Self::Time { format_12h: false }
    }

    pub fn time_12h() -> Self {
        Self::Time { format_12h: true }
    }

    pub fn memory() -> Self {
        Self::Memory
    }

    pub fn fps() -> Self {
        Self::Fps
    }

    pub fn text(value: impl Into<String>) -> Self {
        Self::Text {
            value: value.into(),
        }
    }

    pub fn custom(label: impl Into<String>) -> Self {
        Self::Custom {
            label: label.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusBarPosition {
    Top,
    Bottom,
}

pub struct StatusBarPlugin {
    segments: Vec<StatusBarSegment>,
    separator: String,
    fg_color: &'static str,
    bg_color: &'static str,
    position: StatusBarPosition,
    screen_width: usize,
    screen_height: usize,
    last_fps: u32,
}

impl StatusBarPlugin {
    pub fn new() -> Self {
        Self {
            segments: vec![
                StatusBarSegment::Time { format_12h: false },
                StatusBarSegment::Fps,
                StatusBarSegment::Memory,
            ],
            separator: " | ".to_string(),
            fg_color: "\x1b[38;2;205;214;244m",
            bg_color: "\x1b[48;2;30;30;46m",
            position: StatusBarPosition::Bottom,
            screen_width: 80,
            screen_height: 24,
            last_fps: 0,
        }
    }

    pub fn with_segments(mut self, segments: Vec<StatusBarSegment>) -> Self {
        self.segments = segments;
        self
    }

    pub fn with_separator(mut self, sep: impl Into<String>) -> Self {
        self.separator = sep.into();
        self
    }

    pub fn with_position(mut self, pos: StatusBarPosition) -> Self {
        self.position = pos;
        self
    }

    fn build_status_text(&mut self) -> String {
        let mut parts = Vec::new();

        for segment in &self.segments {
            match segment {
                StatusBarSegment::Time { format_12h } => {
                    let secs = SystemTime::now()
                        .duration_since(SystemTime::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs();
                    let h = ((secs / 3600) % 24) as u8;
                    let m = ((secs / 60) % 60) as u8;
                    let s = (secs % 60) as u8;
                    if *format_12h {
                        let h12 = if h == 0 {
                            12
                        } else if h > 12 {
                            h - 12
                        } else {
                            h
                        };
                        let ampm = if h >= 12 { "PM" } else { "AM" };
                        parts.push(format!("{h12:02}:{m:02}:{s:02} {ampm}"));
                    } else {
                        parts.push(format!("{h:02}:{m:02}:{s:02}"));
                    }
                }
                StatusBarSegment::Memory => {
                    let approx_rss = 0;
                    let approx_heap = 0;
                    parts.push(format!("RSS ~{approx_rss}MB / Heap ~{approx_heap}MB"));
                }
                StatusBarSegment::Fps => {
                    parts.push(format!("{} FPS", self.last_fps));
                }
                StatusBarSegment::Text { value } => {
                    parts.push(value.clone());
                }
                StatusBarSegment::Custom { label } => {
                    parts.push(format!("[{label}]"));
                }
            }
        }

        format!(" {} ", parts.join(&self.separator))
    }

    fn paint_status_bar(&mut self, output: &mut String) {
        let text = self.build_status_text();
        let padded = format!("{:<width$}", text, width = self.screen_width);
        let bar_line = format!("{}{}{}\x1b[0m", self.bg_color, self.fg_color, padded);

        match self.position {
            StatusBarPosition::Bottom => {
                output.push('\n');
                output.push_str(&bar_line);
            }
            StatusBarPosition::Top => {
                let rest = std::mem::take(output);
                output.push_str(&bar_line);
                output.push('\n');
                output.push_str(&rest);
            }
        }
    }
}

impl Default for StatusBarPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl StormPlugin for StatusBarPlugin {
    fn name(&self) -> &str {
        "status-bar"
    }

    fn on_activate(&mut self, ctx: &PluginContext) {
        self.screen_width = ctx.width;
        self.screen_height = ctx.height;
    }

    fn on_deactivate(&mut self, _ctx: &PluginContext) {}

    fn on_render(&mut self, output: &mut String) -> PluginResult {
        self.paint_status_bar(output);
        PluginResult::Modified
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
        let plugin = StatusBarPlugin::new();
        assert_eq!(plugin.name(), "status-bar");
    }

    #[test]
    fn test_default_segments() {
        let plugin = StatusBarPlugin::new();
        assert_eq!(plugin.segments.len(), 3);
    }

    #[test]
    fn test_render_appends_bar() {
        let mut plugin = StatusBarPlugin::new();
        plugin.on_activate(&ctx());
        let mut output = String::from("hello");
        let result = plugin.on_render(&mut output);
        assert_eq!(result, PluginResult::Modified);
        assert!(output.len() > 5);
    }

    #[test]
    fn test_bottom_position_appends() {
        let mut plugin = StatusBarPlugin::new();
        plugin.on_activate(&ctx());
        plugin.position = StatusBarPosition::Bottom;
        let mut output = String::from("content");
        plugin.on_render(&mut output);
        assert!(output.starts_with("content"));
    }

    #[test]
    fn test_top_position_prepends() {
        let mut plugin = StatusBarPlugin::new();
        plugin.on_activate(&ctx());
        plugin.position = StatusBarPosition::Top;
        let mut output = String::from("content");
        plugin.on_render(&mut output);
        assert!(output.contains("content"));
    }

    #[test]
    fn test_custom_segments() {
        let plugin = StatusBarPlugin::new().with_segments(vec![
            StatusBarSegment::text("MyApp v1.0"),
            StatusBarSegment::time(),
            StatusBarSegment::fps(),
        ]);
        assert_eq!(plugin.segments.len(), 3);
    }

    #[test]
    fn test_resize_updates_dimensions() {
        let mut plugin = StatusBarPlugin::new();
        plugin.on_activate(&ctx());
        plugin.on_resize(120, 40);
        assert_eq!(plugin.screen_width, 120);
        assert_eq!(plugin.screen_height, 40);
    }

    #[test]
    fn test_build_status_text_contains_time() {
        let mut plugin = StatusBarPlugin::new();
        plugin.on_activate(&ctx());
        let text = plugin.build_status_text();
        assert!(text.contains(':'));
    }

    #[test]
    fn test_text_segment() {
        let mut plugin =
            StatusBarPlugin::new().with_segments(vec![StatusBarSegment::text("hello")]);
        plugin.on_activate(&ctx());
        let text = plugin.build_status_text();
        assert!(text.contains("hello"));
    }

    #[test]
    fn test_custom_separator() {
        let plugin = StatusBarPlugin::new().with_separator(" :: ");
        assert_eq!(plugin.separator, " :: ");
    }
}
