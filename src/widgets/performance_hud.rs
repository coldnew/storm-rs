//! Performance HUD widget.

/// Named metric for PerformanceHUD.
#[derive(Debug, Clone)]
pub struct Metric {
    pub name: String,
    pub value: f64,
    pub unit: String,
}

impl Metric {
    pub fn new(name: &str, value: f64, unit: &str) -> Self {
        Self {
            name: name.to_string(),
            value,
            unit: unit.to_string(),
        }
    }
}

/// Developer HUD for runtime performance.
pub struct PerformanceHUD {
    pub metrics: Vec<Metric>,
}

impl PerformanceHUD {
    pub fn new() -> Self {
        Self {
            metrics: Vec::new(),
        }
    }

    pub fn with_metric(mut self, metric: Metric) -> Self {
        self.metrics.push(metric);
        self
    }

    pub fn render(&self) -> String {
        if self.metrics.is_empty() {
            return "perf: n/a".to_string();
        }
        self.metrics
            .iter()
            .map(|m| format!("{}: {:.2} {}", m.name, m.value, m.unit))
            .collect::<Vec<_>>()
            .join(" | ")
    }
}

impl Default for PerformanceHUD {
    fn default() -> Self {
        Self::new()
    }
}
