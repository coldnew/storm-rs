//! Streaming text widget for AI token-by-token display.

/// Streaming text properties.
#[derive(Debug, Clone, Default)]
pub struct StreamingTextProps {
    pub max_width: usize,
    pub show_cursor: bool,
    pub cursor_char: String,
    pub color: Option<String>,
    pub speed: f32,
}

/// Streaming text widget that simulates token-by-token display.
pub struct StreamingText {
    props: StreamingTextProps,
    content: String,
    visible_length: usize,
    is_complete: bool,
    pub repeat_count: Option<u32>,
    pub cycle_index: u32,
    pub yoyo: bool,
    pub reverse: bool,
}

impl StreamingText {
    pub fn new() -> Self {
        Self {
            props: StreamingTextProps {
                max_width: 80,
                show_cursor: true,
                cursor_char: "▊".to_string(),
                color: None,
                speed: 1.0,
            },
            content: String::new(),
            visible_length: 0,
            is_complete: false,
            repeat_count: None,
            cycle_index: 0,
            yoyo: false,
            reverse: false,
        }
    }

    pub fn with_content(mut self, content: &str) -> Self {
        self.content = content.to_string();
        self.visible_length = content.len();
        self.is_complete = true;
        self
    }

    pub fn with_max_width(mut self, width: usize) -> Self {
        self.props.max_width = width;
        self
    }

    pub fn speed(mut self, speed: f32) -> Self {
        self.props.speed = speed.max(0.01);
        self
    }

    pub fn repeat(mut self, count: u32) -> Self {
        self.repeat_count = Some(count);
        self
    }

    pub fn repeat_infinite(mut self) -> Self {
        self.repeat_count = None;
        self
    }

    pub fn yoyo(mut self, enabled: bool) -> Self {
        self.yoyo = enabled;
        self
    }

    pub fn with_cursor(mut self, show: bool, cursor_char: &str) -> Self {
        self.props.show_cursor = show;
        self.props.cursor_char = cursor_char.to_string();
        self
    }

    pub fn with_color(mut self, color: &str) -> Self {
        self.props.color = Some(color.to_string());
        self
    }

    pub fn start_empty(mut self) -> Self {
        self.visible_length = 0;
        self.is_complete = false;
        self
    }

    /// Set the visible portion of the text (for streaming effect).
    pub fn set_visible_length(&mut self, length: usize) {
        self.visible_length = length.min(self.content.len());
        self.is_complete = self.visible_length >= self.content.len();
    }

    /// Advance streaming by a number of characters.
    pub fn stream_chars(&mut self, count: usize) {
        let chars_to_show = (self.visible_length + count).min(self.content.len());
        self.visible_length = chars_to_show;
        self.is_complete = self.visible_length >= self.content.len();
    }

    pub fn tick(mut self) -> Self {
        self = self.tick_by(1.0);
        self
    }

    pub fn tick_by(mut self, delta: f32) -> Self {
        if delta <= 0.0 {
            return self;
        }

        let total = self.content.chars().count();
        if total == 0 {
            self.visible_length = 0;
            self.is_complete = true;
            return self;
        }

        let step = ((delta * self.props.speed).round() as usize).max(1);
        for _ in 0..step {
            if self.reverse {
                if self.visible_length > 0 {
                    self.visible_length -= 1;
                } else if self.can_advance_cycle() {
                    self.cycle_index += 1;
                    if self.yoyo {
                        self.reverse = false;
                        self.visible_length = 1;
                    } else {
                        self.visible_length = total.saturating_sub(1);
                    }
                }
            } else if self.visible_length < total {
                self.visible_length += 1;
            } else if self.can_advance_cycle() {
                self.cycle_index += 1;
                if self.yoyo {
                    self.reverse = true;
                    self.visible_length = total.saturating_sub(1);
                } else {
                    self.visible_length = 0;
                }
            }
        }

        self.is_complete = self.visible_length >= total;
        self
    }

    fn can_advance_cycle(&self) -> bool {
        match self.repeat_count {
            None => true,
            Some(limit) => self.cycle_index < limit,
        }
    }

    pub fn is_complete(&self) -> bool {
        self.is_complete
    }

    pub fn render(&self) -> String {
        let mut parts = Vec::new();

        if let Some(ref color) = self.props.color {
            parts.push(format!("\x1b[38;2;{}m", color));
        }

        let visible_text: String = self.content.chars().take(self.visible_length).collect();

        // Word wrap
        let lines = wrap_text(&visible_text, self.props.max_width);
        parts.push(lines.join("\n"));

        if self.props.show_cursor && !self.is_complete {
            parts.push(self.props.cursor_char.clone());
        }

        if self.props.color.is_some() {
            parts.push("\x1b[0m".to_string());
        }

        parts.concat()
    }
}

impl Default for StreamingText {
    fn default() -> Self {
        Self::new()
    }
}

fn wrap_text(text: &str, max_width: usize) -> Vec<String> {
    if max_width == 0 {
        return vec![text.to_string()];
    }

    let mut lines = Vec::new();
    let mut current_line = String::new();
    let mut current_width = 0;

    for word in text.split_whitespace() {
        let word_width = word.chars().count();
        if current_width + word_width > max_width && !current_line.is_empty() {
            lines.push(current_line);
            current_line = word.to_string();
            current_width = word_width;
        } else {
            if !current_line.is_empty() {
                current_line.push(' ');
                current_width += 1;
            }
            current_line.push_str(word);
            current_width += word_width;
        }
    }

    if !current_line.is_empty() {
        lines.push(current_line);
    }

    if lines.is_empty() {
        lines.push(String::new());
    }

    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_streaming_text() {
        let widget = StreamingText::new().with_content("Hello, World!");
        assert!(widget.is_complete());
        let rendered = widget.render();
        assert!(rendered.contains("Hello, World!"));
    }

    #[test]
    fn test_streaming_partial() {
        let mut widget = StreamingText::new().with_content("Hello, World!");
        widget.set_visible_length(5);
        assert!(!widget.is_complete());
        let rendered = widget.render();
        assert!(rendered.contains("Hello"));
        assert!(rendered.contains("▊"));
    }

    #[test]
    fn test_stream_chars() {
        let mut widget = StreamingText::new().with_content("Hello, World!");
        widget.set_visible_length(0);
        widget.stream_chars(5);
        assert_eq!(widget.visible_length, 5);
    }

    #[test]
    fn test_wrap_text() {
        let lines = wrap_text("hello world foo bar", 10);
        assert!(lines.len() >= 2);
    }

    #[test]
    fn test_streaming_repeat_limit_stops() {
        let widget = StreamingText::new()
            .with_content("abcd")
            .start_empty()
            .repeat(0)
            .speed(10.0)
            .tick_by(1.0);
        assert_eq!(widget.visible_length, 4);
    }

    #[test]
    fn test_streaming_yoyo_reverses() {
        let widget = StreamingText::new()
            .with_content("abcd")
            .start_empty()
            .repeat_infinite()
            .yoyo(true)
            .speed(1.0)
            .tick_by(4.0)
            .tick_by(1.0);
        assert!(widget.reverse || widget.visible_length <= 3);
    }

    #[test]
    fn test_streaming_zero_delta_noop() {
        let widget = StreamingText::new()
            .with_content("abcd")
            .start_empty()
            .tick_by(0.0);
        assert_eq!(widget.visible_length, 0);
    }
}
