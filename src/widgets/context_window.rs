//! Context window widget.

/// Context window usage widget.
pub struct ContextWindow {
    pub used_tokens: usize,
    pub total_tokens: usize,
}

impl ContextWindow {
    pub fn new(used_tokens: usize, total_tokens: usize) -> Self {
        Self {
            used_tokens,
            total_tokens: total_tokens.max(1),
        }
    }

    pub fn percent(&self) -> f64 {
        (self.used_tokens as f64 / self.total_tokens as f64) * 100.0
    }

    pub fn render(&self) -> String {
        let p = self.percent().clamp(0.0, 100.0);
        let filled = ((p / 100.0) * 20.0).round() as usize;
        format!(
            "ctx [{}{}] {}/{} ({:.1}%)",
            "#".repeat(filled),
            "-".repeat(20 - filled),
            self.used_tokens,
            self.total_tokens,
            p
        )
    }
}
