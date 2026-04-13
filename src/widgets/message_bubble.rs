//! Message bubble widget for chat-style display.

/// Message role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageRole {
    User,
    Assistant,
    System,
    Tool,
}

impl MessageRole {
    pub fn symbol(&self) -> &str {
        match self {
            MessageRole::User => "U",
            MessageRole::Assistant => "A",
            MessageRole::System => "S",
            MessageRole::Tool => "T",
        }
    }

    pub fn color(&self) -> &str {
        match self {
            MessageRole::User => "#D4D4D4",
            MessageRole::Assistant => "#82AAFF",
            MessageRole::System => "#505050",
            MessageRole::Tool => "#82AAFF",
        }
    }
}

/// Message bubble widget.
pub struct MessageBubble {
    pub role: MessageRole,
    pub content: String,
    pub max_width: usize,
    pub show_header: bool,
}

impl MessageBubble {
    pub fn new(role: MessageRole, content: &str) -> Self {
        Self {
            role,
            content: content.to_string(),
            max_width: 70,
            show_header: true,
        }
    }

    pub fn with_max_width(mut self, width: usize) -> Self {
        self.max_width = width;
        self
    }

    pub fn with_header(mut self, show: bool) -> Self {
        self.show_header = show;
        self
    }

    pub fn render(&self) -> String {
        let mut parts = Vec::new();

        if self.show_header {
            parts.push(format!(
                "\x1b[38;2;{}m[{}] \x1b[0m",
                self.role.color(),
                self.role.symbol()
            ));
        }

        // Simple word wrap
        let mut current_line = String::new();
        let mut current_width = 0;

        for word in self.content.split_whitespace() {
            let w = word.chars().count();
            if current_width + w > self.max_width && !current_line.is_empty() {
                parts.push(current_line);
                current_line = word.to_string();
                current_width = w;
            } else {
                if !current_line.is_empty() {
                    current_line.push(' ');
                    current_width += 1;
                }
                current_line.push_str(word);
                current_width += w;
            }
        }
        if !current_line.is_empty() {
            parts.push(current_line);
        }

        parts.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_bubble() {
        let bubble = MessageBubble::new(MessageRole::Assistant, "Hello, how can I help?");
        let rendered = bubble.render();
        assert!(rendered.contains("[A]"));
        assert!(rendered.contains("Hello"));
    }

    #[test]
    fn test_message_roles() {
        assert_eq!(MessageRole::User.symbol(), "U");
        assert_eq!(MessageRole::Assistant.color(), "#82AAFF");
    }

    #[test]
    fn test_message_no_header() {
        let bubble = MessageBubble::new(MessageRole::User, "test").with_header(false);
        let rendered = bubble.render();
        assert!(!rendered.contains("[U]"));
        assert!(rendered.contains("test"));
    }
}
