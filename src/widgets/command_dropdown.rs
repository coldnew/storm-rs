//! Command dropdown widget.

/// Command dropdown widget for AI command suggestions.
pub struct CommandDropdown {
    pub commands: Vec<String>,
    pub selected: usize,
}

impl CommandDropdown {
    pub fn new(commands: Vec<String>) -> Self {
        Self {
            commands,
            selected: 0,
        }
    }

    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected.min(self.commands.len().saturating_sub(1));
        self
    }

    pub fn render(&self) -> String {
        self.commands
            .iter()
            .enumerate()
            .map(|(i, c)| {
                if i == self.selected {
                    format!("> {}", c)
                } else {
                    format!("  {}", c)
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
