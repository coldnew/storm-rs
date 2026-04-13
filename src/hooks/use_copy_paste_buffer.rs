//! useCopyPasteBuffer hook.

/// Copy/paste buffer management.
pub struct CopyPasteBufferHook {
    pub buffer: String,
    pub is_selecting: bool,
    pub selection_start: Option<(usize, usize)>,
    pub selection_end: Option<(usize, usize)>,
}

impl CopyPasteBufferHook {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
            is_selecting: false,
            selection_start: None,
            selection_end: None,
        }
    }

    pub fn start_selection(&mut self, row: usize, col: usize) {
        self.is_selecting = true;
        self.selection_start = Some((row, col));
        self.selection_end = Some((row, col));
    }

    pub fn extend_selection(&mut self, row: usize, col: usize) {
        if self.is_selecting {
            self.selection_end = Some((row, col));
        }
    }

    pub fn end_selection(&mut self) {
        self.is_selecting = false;
    }

    pub fn copy(&mut self, text: &str) {
        self.buffer = text.to_string();
    }

    pub fn paste(&self) -> &str {
        &self.buffer
    }

    pub fn has_selection(&self) -> bool {
        self.selection_start.is_some() && self.selection_end.is_some()
    }
}

impl Default for CopyPasteBufferHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_copy_paste_flow() {
        let mut hook = CopyPasteBufferHook::new();
        hook.copy("selected text");
        assert_eq!(hook.paste(), "selected text");
    }
}
