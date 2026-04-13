//! useForceUpdate hook.

/// Force update hook for triggering re-renders.
pub struct ForceUpdateHook {
    pub generation: usize,
}

impl ForceUpdateHook {
    pub fn new() -> Self {
        Self { generation: 0 }
    }

    pub fn force_update(&mut self) -> usize {
        self.generation += 1;
        self.generation
    }

    pub fn needs_update(&self, last_seen: usize) -> bool {
        self.generation > last_seen
    }
}

impl Default for ForceUpdateHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_force_update_increments() {
        let mut hook = ForceUpdateHook::new();
        assert_eq!(hook.force_update(), 1);
        assert_eq!(hook.force_update(), 2);
        assert!(hook.needs_update(1));
    }
}
