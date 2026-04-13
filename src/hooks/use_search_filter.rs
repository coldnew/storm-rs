//! SearchFilter hook - text filtering and search state.

/// Search state.
#[derive(Debug, Clone, Default)]
pub struct SearchState {
    pub query: String,
    pub is_active: bool,
    pub match_count: usize,
    pub current_match: usize,
}

/// Search hook for text filtering.
pub struct SearchHook {
    state: SearchState,
}

impl SearchHook {
    pub fn new() -> Self {
        Self {
            state: SearchState::default(),
        }
    }

    pub fn set_query(&mut self, query: &str) {
        self.state.query = query.to_string();
        self.state.is_active = !query.is_empty();
    }

    pub fn activate(&mut self) {
        self.state.is_active = true;
    }

    pub fn deactivate(&mut self) {
        self.state.is_active = false;
        self.state.query.clear();
        self.state.match_count = 0;
        self.state.current_match = 0;
    }

    pub fn update_matches(&mut self, count: usize) {
        self.state.match_count = count;
        self.state.current_match = if count > 0 { 1 } else { 0 };
    }

    pub fn next_match(&mut self) {
        if self.state.match_count > 0 {
            self.state.current_match = (self.state.current_match % self.state.match_count) + 1;
        }
    }

    pub fn prev_match(&mut self) {
        if self.state.match_count > 0 {
            if self.state.current_match <= 1 {
                self.state.current_match = self.state.match_count;
            } else {
                self.state.current_match -= 1;
            }
        }
    }

    pub fn state(&self) -> &SearchState {
        &self.state
    }

    pub fn filter_matches<'a>(&self, items: &'a [String]) -> Vec<&'a String> {
        if !self.state.is_active || self.state.query.is_empty() {
            return items.iter().collect();
        }
        let query_lower = self.state.query.to_lowercase();
        items
            .iter()
            .filter(|item| item.to_lowercase().contains(&query_lower))
            .collect()
    }

    pub fn clear(&mut self) {
        self.state = SearchState::default();
    }
}

impl Default for SearchHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_hook() {
        let mut hook = SearchHook::new();
        assert!(!hook.state().is_active);

        hook.set_query("hello");
        assert!(hook.state().is_active);
        assert_eq!(hook.state().query, "hello");

        hook.deactivate();
        assert!(!hook.state().is_active);
    }

    #[test]
    fn test_filter_matches() {
        let mut hook = SearchHook::new();
        let items = vec![
            "apple".to_string(),
            "banana".to_string(),
            "apricot".to_string(),
        ];

        hook.set_query("ap");
        let filtered = hook.filter_matches(&items);
        assert_eq!(filtered.len(), 2);

        hook.set_query("xyz");
        let filtered = hook.filter_matches(&items);
        assert_eq!(filtered.len(), 0);
    }

    #[test]
    fn test_match_navigation() {
        let mut hook = SearchHook::new();
        hook.update_matches(5);
        assert_eq!(hook.state().current_match, 1);

        hook.next_match();
        assert_eq!(hook.state().current_match, 2);

        hook.prev_match();
        assert_eq!(hook.state().current_match, 1);
    }
}
