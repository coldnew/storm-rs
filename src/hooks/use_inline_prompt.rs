//! useInlinePrompt hook.

/// Inline prompt hook for inline editing.
pub struct InlinePromptHook {
    pub is_active: bool,
    pub value: String,
    pub placeholder: String,
}

impl InlinePromptHook {
    pub fn new() -> Self {
        Self {
            is_active: false,
            value: String::new(),
            placeholder: String::new(),
        }
    }

    pub fn activate(&mut self, placeholder: &str) {
        self.is_active = true;
        self.value.clear();
        self.placeholder = placeholder.to_string();
    }

    pub fn deactivate(&mut self) {
        self.is_active = false;
    }

    pub fn set_value(&mut self, value: &str) {
        self.value = value.to_string();
    }

    pub fn submit(&mut self) -> String {
        let result = self.value.clone();
        self.is_active = false;
        self.value.clear();
        result
    }

    pub fn cancel(&mut self) {
        self.is_active = false;
        self.value.clear();
    }
}

impl Default for InlinePromptHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inline_prompt_submit() {
        let mut hook = InlinePromptHook::new();
        hook.activate("Enter value");
        hook.set_value("hello");
        let result = hook.submit();
        assert_eq!(result, "hello");
        assert!(!hook.is_active);
    }
}
