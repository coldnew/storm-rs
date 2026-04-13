//! useTypeahead hook.

/// Typeahead hook for autocomplete suggestion management.
pub struct TypeaheadHook {
    pub suggestions: Vec<String>,
    pub query: String,
    pub selected_index: usize,
}

impl TypeaheadHook {
    pub fn new(suggestions: Vec<String>) -> Self {
        Self {
            suggestions,
            query: String::new(),
            selected_index: 0,
        }
    }

    pub fn set_query(&mut self, query: &str) {
        self.query = query.to_string();
        self.selected_index = 0;
    }

    pub fn filtered(&self) -> Vec<&str> {
        self.suggestions
            .iter()
            .filter(|s| s.to_lowercase().starts_with(&self.query.to_lowercase()))
            .map(|s| s.as_str())
            .collect()
    }

    pub fn select_next(&mut self) {
        let len = self.filtered().len();
        if len > 0 {
            self.selected_index = (self.selected_index + 1) % len;
        }
    }

    pub fn select_prev(&mut self) {
        let len = self.filtered().len();
        if len > 0 {
            self.selected_index = (self.selected_index + len - 1) % len;
        }
    }

    pub fn selected(&self) -> Option<&str> {
        self.filtered().get(self.selected_index).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_typeahead_filter() {
        let mut hook = TypeaheadHook::new(vec!["apple".into(), "apricot".into(), "banana".into()]);
        hook.set_query("ap");
        assert_eq!(hook.filtered(), vec!["apple", "apricot"]);
    }

    #[test]
    fn test_typeahead_navigation() {
        let mut hook = TypeaheadHook::new(vec!["apple".into(), "apricot".into(), "banana".into()]);
        hook.set_query("ap");
        assert_eq!(hook.selected(), Some("apple"));
        hook.select_next();
        assert_eq!(hook.selected(), Some("apricot"));
    }
}
