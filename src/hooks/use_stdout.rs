//! useStdout hook.

/// Stdout hook for writing to stdout buffer.
pub struct StdoutHook {
    pub buffer: String,
}

impl StdoutHook {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
        }
    }

    pub fn write(&mut self, msg: &str) {
        self.buffer.push_str(msg);
    }

    pub fn flush(&mut self) -> String {
        std::mem::take(&mut self.buffer)
    }
}

impl Default for StdoutHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stdout_write_and_flush() {
        let mut hook = StdoutHook::new();
        hook.write("hello ");
        hook.write("world");
        let output = hook.flush();
        assert_eq!(output, "hello world");
        assert!(hook.buffer.is_empty());
    }
}
