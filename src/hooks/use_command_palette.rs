//! useCommandPalette hook.

/// Command palette state management.
pub struct CommandPaletteHook {
    pub is_open: bool,
    pub query: String,
    pub selected_index: usize,
    pub filtered: Vec<String>,
    pub commands: Vec<String>,
}

impl CommandPaletteHook {
    pub fn new(commands: Vec<String>) -> Self {
        let filtered = commands.clone();
        Self {
            is_open: false,
            query: String::new(),
            selected_index: 0,
            filtered,
            commands,
        }
    }

    pub fn open(&mut self) {
        self.is_open = true;
        self.query.clear();
        self.selected_index = 0;
        self.filtered = self.commands.clone();
    }

    pub fn close(&mut self) {
        self.is_open = false;
    }

    pub fn set_query(&mut self, query: &str) {
        self.query = query.to_string();
        let q = query.to_lowercase();
        self.filtered = self
            .commands
            .iter()
            .filter(|c| c.to_lowercase().contains(&q))
            .cloned()
            .collect();
        self.selected_index = 0;
    }

    pub fn select_next(&mut self) {
        if !self.filtered.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.filtered.len();
        }
    }

    pub fn select_prev(&mut self) {
        if !self.filtered.is_empty() {
            self.selected_index =
                (self.selected_index + self.filtered.len() - 1) % self.filtered.len();
        }
    }

    pub fn selected_command(&self) -> Option<&str> {
        self.filtered.get(self.selected_index).map(|s| s.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_palette_filter() {
        let mut hook = CommandPaletteHook::new(vec![
            "Open File".to_string(),
            "Save".to_string(),
            "Close".to_string(),
        ]);
        hook.set_query("file");
        assert_eq!(hook.filtered.len(), 1);
        assert_eq!(hook.selected_command(), Some("Open File"));
    }
}
