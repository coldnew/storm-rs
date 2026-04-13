//! useStderr hook.

/// Stderr hook for writing to stderr buffer.
pub struct StderrHook {
    pub buffer: String,
}

impl StderrHook {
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

impl Default for StderrHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stderr_write_and_flush() {
        let mut hook = StderrHook::new();
        hook.write("error: ");
        hook.write("bad input");
        let output = hook.flush();
        assert_eq!(output, "error: bad input");
        assert!(hook.buffer.is_empty());
    }
}
