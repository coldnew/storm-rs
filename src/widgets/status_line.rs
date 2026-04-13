//! Status line widget for displaying status messages.

/// Status level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusLevel {
    Info,
    Success,
    Warning,
    Error,
    Loading,
}

impl StatusLevel {
    pub fn icon(&self) -> &str {
        match self {
            StatusLevel::Info => "ℹ",
            StatusLevel::Success => "✓",
            StatusLevel::Warning => "⚠",
            StatusLevel::Error => "✗",
            StatusLevel::Loading => "⟳",
        }
    }

    pub fn color(&self) -> &str {
        match self {
            StatusLevel::Info => "#7AA2F7",
            StatusLevel::Success => "#34D399",
            StatusLevel::Warning => "#FBBF24",
            StatusLevel::Error => "#F87171",
            StatusLevel::Loading => "#82AAFF",
        }
    }
}

/// Status line widget.
pub struct StatusLine {
    pub level: StatusLevel,
    pub message: String,
    pub width: usize,
}

impl StatusLine {
    pub fn new(level: StatusLevel, message: &str) -> Self {
        Self {
            level,
            message: message.to_string(),
            width: 80,
        }
    }

    pub fn with_width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }

    pub fn render(&self) -> String {
        let icon = self.level.icon();
        let text = format!(" {} {}", icon, self.message);
        let padded = format!("{:<width$}", text, width = self.width);
        format!("\x1b[38;2;{}m{}\x1b[0m", self.level.color(), padded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_status_line() {
        let status = StatusLine::new(StatusLevel::Success, "Build complete");
        let rendered = status.render();
        assert!(rendered.contains("✓"));
        assert!(rendered.contains("Build complete"));
    }

    #[test]
    fn test_status_levels() {
        assert_eq!(StatusLevel::Info.icon(), "ℹ");
        assert_eq!(StatusLevel::Error.icon(), "✗");
        assert_eq!(StatusLevel::Loading.icon(), "⟳");
    }
}
