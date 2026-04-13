//! useWizard hook.

/// Wizard hook for multi-step wizard navigation.
pub struct WizardHook {
    pub current_step: usize,
    pub total_steps: usize,
}

impl WizardHook {
    pub fn new(total_steps: usize) -> Self {
        Self {
            current_step: 0,
            total_steps,
        }
    }

    pub fn next(&mut self) -> bool {
        if self.current_step + 1 < self.total_steps {
            self.current_step += 1;
            true
        } else {
            false
        }
    }

    pub fn prev(&mut self) -> bool {
        if self.current_step > 0 {
            self.current_step -= 1;
            true
        } else {
            false
        }
    }

    pub fn is_first(&self) -> bool {
        self.current_step == 0
    }

    pub fn is_last(&self) -> bool {
        self.current_step + 1 >= self.total_steps
    }

    pub fn go_to(&mut self, step: usize) {
        if step < self.total_steps {
            self.current_step = step;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wizard_navigation() {
        let mut hook = WizardHook::new(4);
        assert!(hook.is_first());
        assert!(!hook.is_last());
        hook.next();
        hook.next();
        hook.next();
        assert!(hook.is_last());
        assert!(!hook.is_first());
        assert!(!hook.next());
    }

    #[test]
    fn test_wizard_prev() {
        let mut hook = WizardHook::new(3);
        assert!(!hook.prev());
        hook.next();
        assert!(hook.prev());
        assert_eq!(hook.current_step, 0);
    }
}
