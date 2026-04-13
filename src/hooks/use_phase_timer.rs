//! usePhaseTimer hook.

/// Phase timer hook for multi-phase timing.
pub struct PhaseTimerHook {
    pub phases: Vec<Phase>,
    pub current_phase: usize,
    pub elapsed_ms: u64,
    pub is_running: bool,
}

#[derive(Debug, Clone)]
pub struct Phase {
    pub name: String,
    pub duration_ms: u64,
}

impl PhaseTimerHook {
    pub fn new(phases: Vec<Phase>) -> Self {
        Self {
            phases,
            current_phase: 0,
            elapsed_ms: 0,
            is_running: false,
        }
    }

    pub fn start(&mut self) {
        self.is_running = true;
        self.current_phase = 0;
        self.elapsed_ms = 0;
    }

    pub fn tick(&mut self, delta_ms: u64) {
        if !self.is_running {
            return;
        }
        self.elapsed_ms += delta_ms;
        let mut cumulative = 0u64;
        for (i, phase) in self.phases.iter().enumerate() {
            cumulative += phase.duration_ms;
            if self.elapsed_ms < cumulative {
                self.current_phase = i;
                return;
            }
        }
        self.current_phase = self.phases.len().saturating_sub(1);
        self.is_running = false;
    }

    pub fn phase_progress(&self) -> f32 {
        if self.phases.is_empty() {
            return 1.0;
        }
        let phase = &self.phases[self.current_phase];
        let prev_cumulative: u64 = self.phases[..self.current_phase]
            .iter()
            .map(|p| p.duration_ms)
            .sum();
        let phase_elapsed = self.elapsed_ms.saturating_sub(prev_cumulative);
        (phase_elapsed as f32 / phase.duration_ms as f32).min(1.0)
    }

    pub fn current_phase_name(&self) -> Option<&str> {
        self.phases.get(self.current_phase).map(|p| p.name.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_phase_timer_progression() {
        let mut hook = PhaseTimerHook::new(vec![
            Phase {
                name: "warmup".into(),
                duration_ms: 100,
            },
            Phase {
                name: "active".into(),
                duration_ms: 200,
            },
        ]);
        hook.start();
        hook.tick(50);
        assert_eq!(hook.current_phase_name(), Some("warmup"));
        hook.tick(100);
        assert_eq!(hook.current_phase_name(), Some("active"));
    }
}
