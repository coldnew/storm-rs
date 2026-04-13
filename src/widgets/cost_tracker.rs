//! Cost tracker widget.

/// Cost tracker for token usage.
pub struct CostTracker {
    pub input_tokens: usize,
    pub output_tokens: usize,
    pub input_cost_per_million: f64,
    pub output_cost_per_million: f64,
}

impl CostTracker {
    pub fn new() -> Self {
        Self {
            input_tokens: 0,
            output_tokens: 0,
            input_cost_per_million: 0.0,
            output_cost_per_million: 0.0,
        }
    }

    pub fn with_usage(mut self, input_tokens: usize, output_tokens: usize) -> Self {
        self.input_tokens = input_tokens;
        self.output_tokens = output_tokens;
        self
    }

    pub fn with_rates(mut self, input_cost_per_million: f64, output_cost_per_million: f64) -> Self {
        self.input_cost_per_million = input_cost_per_million;
        self.output_cost_per_million = output_cost_per_million;
        self
    }

    pub fn total_cost(&self) -> f64 {
        (self.input_tokens as f64 / 1_000_000.0) * self.input_cost_per_million
            + (self.output_tokens as f64 / 1_000_000.0) * self.output_cost_per_million
    }

    pub fn render(&self) -> String {
        format!(
            "cost in:{} out:{} total:${:.4}",
            self.input_tokens,
            self.output_tokens,
            self.total_cost()
        )
    }
}

impl Default for CostTracker {
    fn default() -> Self {
        Self::new()
    }
}
