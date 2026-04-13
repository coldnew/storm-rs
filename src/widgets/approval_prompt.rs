//! Approval prompt widget.

/// Approval prompt used for allow/deny decisions.
pub struct ApprovalPrompt {
    pub title: String,
    pub details: String,
    pub selected_allow: bool,
}

impl ApprovalPrompt {
    pub fn new(title: &str, details: &str) -> Self {
        Self {
            title: title.to_string(),
            details: details.to_string(),
            selected_allow: true,
        }
    }

    pub fn selected_allow(mut self, selected_allow: bool) -> Self {
        self.selected_allow = selected_allow;
        self
    }

    pub fn render(&self) -> String {
        let allow = if self.selected_allow {
            "[Allow]"
        } else {
            " Allow "
        };
        let deny = if self.selected_allow {
            " Deny "
        } else {
            "[Deny]"
        };
        format!("{}\n{}\n{}  {}", self.title, self.details, allow, deny)
    }
}
