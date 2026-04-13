//! usePaste hook.

/// Paste hook for bracketed paste detection.
pub struct PasteHook {
    pub is_pasting: bool,
    pub buffer: String,
}

impl PasteHook {
    pub fn new() -> Self {
        Self {
            is_pasting: false,
            buffer: String::new(),
        }
    }

    pub fn start_paste(&mut self) {
        self.is_pasting = true;
        self.buffer.clear();
    }

    pub fn append(&mut self, text: &str) {
        if self.is_pasting {
            self.buffer.push_str(text);
        }
    }

    pub fn end_paste(&mut self) -> String {
        self.is_pasting = false;
        self.buffer.drain(..).collect()
    }
}

impl Default for PasteHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_paste_flow() {
        let mut hook = PasteHook::new();
        hook.start_paste();
        hook.append("hello ");
        hook.append("world");
        let result = hook.end_paste();
        assert_eq!(result, "hello world");
    }
}
