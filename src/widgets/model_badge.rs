//! Model badge widget for displaying AI model information.

/// Model information.
#[derive(Debug, Clone)]
pub struct ModelInfo {
    pub name: String,
    pub provider: String,
    pub context_window: usize,
    pub cost_per_million_tokens: f64,
}

/// Model badge widget.
pub struct ModelBadge {
    pub model: ModelInfo,
    pub compact: bool,
}

impl ModelBadge {
    pub fn new(model: ModelInfo) -> Self {
        Self {
            model,
            compact: false,
        }
    }

    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    pub fn render(&self) -> String {
        if self.compact {
            format!("{} ({})", self.model.name, self.model.provider)
        } else {
            format!(
                "{} | {} | {}K ctx | ${:.2}/1M",
                self.model.name,
                self.model.provider,
                self.model.context_window / 1000,
                self.model.cost_per_million_tokens
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_badge() {
        let model = ModelInfo {
            name: "gpt-4".to_string(),
            provider: "OpenAI".to_string(),
            context_window: 128_000,
            cost_per_million_tokens: 30.0,
        };
        let badge = ModelBadge::new(model);
        let rendered = badge.render();
        assert!(rendered.contains("gpt-4"));
        assert!(rendered.contains("OpenAI"));
    }

    #[test]
    fn test_model_badge_compact() {
        let model = ModelInfo {
            name: "claude".to_string(),
            provider: "Anthropic".to_string(),
            context_window: 200_000,
            cost_per_million_tokens: 15.0,
        };
        let badge = ModelBadge::new(model).compact();
        let rendered = badge.render();
        assert!(rendered.contains("claude"));
        assert!(rendered.contains("Anthropic"));
        assert!(!rendered.contains("ctx"));
    }
}
