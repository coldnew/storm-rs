//! Testing utilities for Storm components.

use crate::core::buffer::ScreenBuffer;
use crate::input::manager::InputManager;
use crate::input::types::KeyName;

/// Mock input manager for testing.
pub struct MockInputManager {
    pub events: Vec<String>,
}

impl MockInputManager {
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    pub fn push_key(&mut self, key: &str) {
        self.events.push(key.to_string());
    }

    pub fn push_sequence(&mut self, seq: &[u8]) {
        let hex = seq
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect::<Vec<_>>()
            .join("");
        self.events.push(format!("raw:{}", hex));
    }
}

impl Default for MockInputManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Test input manager that simulates user input.
pub struct TestInputManager {
    buffer: Vec<u8>,
}

impl TestInputManager {
    pub fn new() -> Self {
        Self { buffer: Vec::new() }
    }

    pub fn type_text(&mut self, text: &str) {
        self.buffer.extend_from_slice(text.as_bytes());
    }

    pub fn press_key(&mut self, key: &KeyName) {
        match key {
            KeyName::Enter => self.buffer.push(b'\r'),
            KeyName::Escape => self.buffer.push(0x1B),
            KeyName::Backspace => self.buffer.push(0x7F),
            KeyName::Tab => self.buffer.push(b'\t'),
            KeyName::Up => self.buffer.extend_from_slice(b"\x1b[A"),
            KeyName::Down => self.buffer.extend_from_slice(b"\x1b[B"),
            KeyName::Left => self.buffer.extend_from_slice(b"\x1b[D"),
            KeyName::Right => self.buffer.extend_from_slice(b"\x1b[C"),
            KeyName::Char(c) => self.buffer.push(*c as u8),
            _ => {}
        }
    }

    pub fn get_input(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.buffer)
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
    }
}

impl Default for TestInputManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Render output for testing.
pub struct RenderOutput {
    pub buffer: ScreenBuffer,
    pub ansi_output: String,
    pub width: usize,
    pub height: usize,
}

impl RenderOutput {
    /// Get the text content of a specific row.
    pub fn row_text(&self, y: usize) -> String {
        if y >= self.buffer.height {
            return String::new();
        }
        (0..self.buffer.width)
            .map(|x| self.buffer.get_char(x, y))
            .collect()
    }

    /// Get the full text content as a string.
    pub fn full_text(&self) -> String {
        (0..self.buffer.height)
            .map(|y| self.row_text(y))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Check if a specific row contains expected text.
    pub fn assert_row_contains(&self, y: usize, expected: &str) -> bool {
        let text = self.row_text(y);
        text.contains(expected)
    }

    /// Check if the output contains text anywhere.
    pub fn assert_contains(&self, expected: &str) -> bool {
        self.full_text().contains(expected)
    }
}

/// Create a snapshot of render output for comparison.
pub fn create_snapshot(output: &RenderOutput) -> String {
    let mut snapshot = String::new();
    snapshot.push_str(&format!(
        "Width: {}, Height: {}\n",
        output.width, output.height
    ));
    snapshot.push_str("---\n");
    snapshot.push_str(&output.full_text());
    snapshot.push_str("\n---\n");
    snapshot.push_str(&format!("ANSI length: {}\n", output.ansi_output.len()));
    snapshot
}

/// Compare two snapshots.
pub fn compare_snapshots(a: &str, b: &str) -> bool {
    a == b
}

/// Save a snapshot to a file.
pub fn save_snapshot(name: &str, content: &str) -> std::io::Result<()> {
    let path = format!("snapshots/{}.snap", name);
    std::fs::write(&path, content)
}

/// Load a snapshot from a file.
pub fn load_snapshot(name: &str) -> std::io::Result<String> {
    let path = format!("snapshots/{}.snap", name);
    std::fs::read_to_string(&path)
}

/// Create an SVG snapshot for visual testing.
pub fn create_svg_snapshot(output: &RenderOutput) -> String {
    let cell_width = 8;
    let cell_height = 16;
    let svg_width = output.width * cell_width;
    let svg_height = output.height * cell_height;

    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\">\n",
        svg_width, svg_height
    ));
    svg.push_str(&format!(
        "<rect width=\"{}\" height=\"{}\" fill=\"#0A0A0A\"/>\n",
        svg_width, svg_height
    ));
    svg.push_str("<text font-family=\"monospace\" font-size=\"14\" fill=\"#D4D4D4\">\n");

    for y in 0..output.buffer.height {
        let text = output.row_text(y);
        let escaped = text
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        svg.push_str(&format!(
            "<tspan x=\"4\" y=\"{}\">{}</tspan>\n",
            (y + 1) * cell_height,
            escaped
        ));
    }

    svg.push_str("</text>\n</svg>");
    svg
}

/// Fire a key event on an input manager.
pub fn fire_key_event(manager: &mut InputManager, key: &KeyName) {
    let mut test_input = TestInputManager::new();
    test_input.press_key(key);
    let input = test_input.get_input();
    manager.process_input(&input);
}

/// Fire a text input event.
pub fn fire_text_event(manager: &mut InputManager, text: &str) {
    let mut test_input = TestInputManager::new();
    test_input.type_text(text);
    let input = test_input.get_input();
    manager.process_input(&input);
}

/// Create storm matchers for test assertions.
pub struct StormMatchers;

impl StormMatchers {
    pub fn expect_output(output: &RenderOutput, expected: &str) -> bool {
        output.full_text().trim() == expected.trim()
    }

    pub fn expect_contains(output: &RenderOutput, substring: &str) -> bool {
        output.full_text().contains(substring)
    }

    pub fn expect_row(output: &RenderOutput, row: usize, expected: &str) -> bool {
        output.row_text(row).trim() == expected.trim()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_input_manager() {
        let mut mock = MockInputManager::new();
        mock.push_key("q");
        mock.push_key("ctrl+c");
        assert_eq!(mock.events.len(), 2);
    }

    #[test]
    fn test_test_input_manager() {
        let mut manager = TestInputManager::new();
        manager.type_text("hello");
        manager.press_key(&KeyName::Enter);
        let input = manager.get_input();
        assert_eq!(&input[..5], b"hello");
        assert_eq!(input[5], b'\r');
    }

    #[test]
    fn test_render_output_row_text() {
        let buffer = ScreenBuffer::new(10, 3);
        let output = RenderOutput {
            buffer,
            ansi_output: String::new(),
            width: 10,
            height: 3,
        };
        assert_eq!(output.row_text(0), "          ");
        assert_eq!(output.row_text(5), "");
    }

    #[test]
    fn test_create_snapshot() {
        let buffer = ScreenBuffer::new(5, 2);
        let output = RenderOutput {
            buffer,
            ansi_output: "test".to_string(),
            width: 5,
            height: 2,
        };
        let snapshot = create_snapshot(&output);
        assert!(snapshot.contains("Width: 5"));
        assert!(snapshot.contains("ANSI length: 4"));
    }

    #[test]
    fn test_svg_snapshot() {
        let buffer = ScreenBuffer::new(5, 2);
        let output = RenderOutput {
            buffer,
            ansi_output: String::new(),
            width: 5,
            height: 2,
        };
        let svg = create_svg_snapshot(&output);
        assert!(svg.contains("<svg"));
        assert!(svg.contains("</svg>"));
    }

    #[test]
    fn test_storm_matchers() {
        let buffer = ScreenBuffer::new(10, 3);
        let output = RenderOutput {
            buffer,
            ansi_output: String::new(),
            width: 10,
            height: 3,
        };
        assert!(StormMatchers::expect_contains(&output, ""));
    }
}
