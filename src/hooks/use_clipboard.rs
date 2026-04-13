//! useClipboard hook.

/// Clipboard hook for copy/paste operations.
pub struct ClipboardHook {
    pub clipboard: Option<String>,
}

impl ClipboardHook {
    pub fn new() -> Self {
        Self { clipboard: None }
    }

    pub fn copy(&mut self, text: &str) {
        self.clipboard = Some(text.to_string());
    }

    pub fn paste(&self) -> Option<&str> {
        self.clipboard.as_deref()
    }

    pub fn has_content(&self) -> bool {
        self.clipboard.is_some()
    }

    pub fn clear(&mut self) {
        self.clipboard = None;
    }
}

impl Default for ClipboardHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clipboard_copy_paste() {
        let mut hook = ClipboardHook::new();
        hook.copy("hello");
        assert_eq!(hook.paste(), Some("hello"));
    }

    #[test]
    fn test_clipboard_clear() {
        let mut hook = ClipboardHook::new();
        hook.copy("hello");
        hook.clear();
        assert!(!hook.has_content());
    }
}
