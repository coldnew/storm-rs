//! useTextCycler hook.

/// Text cycler hook for cycling through text values.
pub struct TextCyclerHook {
    pub texts: Vec<String>,
    pub current_index: usize,
}

impl TextCyclerHook {
    pub fn new(texts: Vec<String>) -> Self {
        Self {
            texts,
            current_index: 0,
        }
    }

    pub fn current(&self) -> Option<&str> {
        self.texts.get(self.current_index).map(|s| s.as_str())
    }

    pub fn next(&mut self) -> Option<&str> {
        if self.texts.is_empty() {
            return None;
        }
        self.current_index = (self.current_index + 1) % self.texts.len();
        self.texts.get(self.current_index).map(|s| s.as_str())
    }

    pub fn prev(&mut self) -> Option<&str> {
        if self.texts.is_empty() {
            return None;
        }
        self.current_index = (self.current_index + self.texts.len() - 1) % self.texts.len();
        self.texts.get(self.current_index).map(|s| s.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_cycler_next_and_prev() {
        let mut hook = TextCyclerHook::new(vec!["a".into(), "b".into(), "c".into()]);
        assert_eq!(hook.current(), Some("a"));
        assert_eq!(hook.next(), Some("b"));
        assert_eq!(hook.next(), Some("c"));
        assert_eq!(hook.next(), Some("a"));
        assert_eq!(hook.prev(), Some("c"));
    }
}
