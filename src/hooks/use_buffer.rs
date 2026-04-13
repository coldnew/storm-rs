//! useBuffer hook.

/// Buffer hook for text buffer management.
pub struct BufferHook {
    pub lines: Vec<String>,
    pub cursor_row: usize,
    pub cursor_col: usize,
}

impl BufferHook {
    pub fn new() -> Self {
        Self {
            lines: vec![String::new()],
            cursor_row: 0,
            cursor_col: 0,
        }
    }

    pub fn insert(&mut self, ch: char) {
        if let Some(line) = self.lines.get_mut(self.cursor_row) {
            line.insert(self.cursor_col, ch);
            self.cursor_col += 1;
        }
    }

    pub fn new_line(&mut self) {
        let rest = if let Some(line) = self.lines.get_mut(self.cursor_row) {
            let rest: String = line.drain(self.cursor_col..).collect();
            self.cursor_col = 0;
            rest
        } else {
            String::new()
        };
        self.cursor_row += 1;
        self.lines.insert(self.cursor_row, rest);
    }

    pub fn backspace(&mut self) {
        if self.cursor_col > 0 {
            if let Some(line) = self.lines.get_mut(self.cursor_row) {
                line.remove(self.cursor_col - 1);
                self.cursor_col -= 1;
            }
        } else if self.cursor_row > 0 {
            let current = self.lines.remove(self.cursor_row);
            self.cursor_row -= 1;
            self.cursor_col = self.lines[self.cursor_row].len();
            self.lines[self.cursor_row].push_str(&current);
        }
    }

    pub fn text(&self) -> String {
        self.lines.join("\n")
    }
}

impl Default for BufferHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buffer_insert_and_newline() {
        let mut buf = BufferHook::new();
        buf.insert('a');
        buf.insert('b');
        buf.new_line();
        buf.insert('c');
        assert_eq!(buf.text(), "ab\nc");
    }

    #[test]
    fn test_buffer_backspace() {
        let mut buf = BufferHook::new();
        buf.insert('x');
        buf.backspace();
        assert_eq!(buf.text(), "");
    }
}
