//! RichLog component.

/// Log level for rich log entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

/// Rich log entry.
#[derive(Debug, Clone)]
pub struct RichLogEntry {
    pub level: LogLevel,
    pub message: String,
}

impl RichLogEntry {
    pub fn new(level: LogLevel, message: &str) -> Self {
        Self {
            level,
            message: message.to_string(),
        }
    }
}

/// Rich log viewer component.
pub struct RichLog {
    pub entries: Vec<RichLogEntry>,
    pub max_lines: Option<usize>,
}

impl RichLog {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            max_lines: None,
        }
    }

    pub fn with_entry(mut self, entry: RichLogEntry) -> Self {
        self.entries.push(entry);
        self
    }

    pub fn max_lines(mut self, max_lines: usize) -> Self {
        self.max_lines = Some(max_lines.max(1));
        self
    }

    pub fn render(&self) -> String {
        let mut rows: Vec<String> = self
            .entries
            .iter()
            .map(|e| format!("{} {}", level_tag(e.level), e.message))
            .collect();

        if let Some(max) = self.max_lines {
            if rows.len() > max {
                rows = rows.split_off(rows.len() - max);
            }
        }

        rows.join("\n")
    }
}

impl Default for RichLog {
    fn default() -> Self {
        Self::new()
    }
}

fn level_tag(level: LogLevel) -> &'static str {
    match level {
        LogLevel::Trace => "[TRACE]",
        LogLevel::Debug => "[DEBUG]",
        LogLevel::Info => "[INFO ]",
        LogLevel::Warn => "[WARN ]",
        LogLevel::Error => "[ERROR]",
    }
}

fn level_fg(level: LogLevel) -> i32 {
    match level {
        LogLevel::Trace => crate::core::types::parse_color(Some("gray".to_string())),
        LogLevel::Debug => crate::core::types::parse_color(Some("blue".to_string())),
        LogLevel::Info => crate::core::types::parse_color(Some("cyan".to_string())),
        LogLevel::Warn => crate::core::types::parse_color(Some("yellow".to_string())),
        LogLevel::Error => crate::core::types::parse_color(Some("red".to_string())),
    }
}

impl crate::reconciler::paint::Paint for RichLog {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let entries: Vec<&RichLogEntry> = if let Some(max) = self.max_lines {
            if self.entries.len() > max {
                self.entries.iter().skip(self.entries.len() - max).collect()
            } else {
                self.entries.iter().collect()
            }
        } else {
            self.entries.iter().collect()
        };

        for (i, entry) in entries.iter().enumerate() {
            let cy = y + i;
            if cy >= clip.y2 {
                break;
            }
            let tag = level_tag(entry.level);
            let fg = level_fg(entry.level);
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                cy,
                tag.len(),
                tag,
                fg,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::BOLD,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            let msg_x = x + tag.len() + 1;
            let msg_w = width.saturating_sub(tag.len() + 1);
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                msg_x,
                cy,
                msg_w,
                &entry.message,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::NONE,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        if let Some(max) = self.max_lines {
            self.entries.len().min(max)
        } else {
            self.entries.len()
        }
    }
}
