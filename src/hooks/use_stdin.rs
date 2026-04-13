//! useStdin hook.

/// Stdin hook for reading from stdin buffer.
pub struct StdinHook {
    pub buffer: String,
    pub is_raw: bool,
}

impl StdinHook {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
            is_raw: false,
        }
    }

    pub fn read_line(&mut self) -> Option<String> {
        if let Some(idx) = self.buffer.find('\n') {
            let line: String = self.buffer.drain(..=idx).collect();
            Some(line.trim_end_matches('\n').to_string())
        } else {
            None
        }
    }

    pub fn feed(&mut self, input: &str) {
        self.buffer.push_str(input);
    }

    pub fn set_raw(&mut self, raw: bool) {
        self.is_raw = raw;
    }
}

impl Default for StdinHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stdin_read_line() {
        let mut hook = StdinHook::new();
        hook.feed("hello\nworld\n");
        assert_eq!(hook.read_line(), Some("hello".to_string()));
        assert_eq!(hook.read_line(), Some("world".to_string()));
    }
}
