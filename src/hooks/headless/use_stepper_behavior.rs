//! Stepper behavior — keyboard-navigable step progression.

use crate::input::types::{KeyEvent, KeyName};

/// Stepper behavior state and handler.
pub struct StepperBehavior {
    pub current_step: usize,
    pub total_steps: usize,
}

impl StepperBehavior {
    pub fn new(current_step: usize, total_steps: usize) -> Self {
        Self {
            current_step,
            total_steps,
        }
    }

    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        match event.name {
            KeyName::Enter => {
                if self.current_step < self.total_steps.saturating_sub(1) {
                    self.current_step += 1;
                }
                true
            }
            KeyName::Escape => {
                if self.current_step > 0 {
                    self.current_step -= 1;
                }
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stepper_next_and_cancel() {
        let mut sb = StepperBehavior::new(0, 3);
        sb.handle_key(&KeyEvent {
            name: KeyName::Enter,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(sb.current_step, 1);
        sb.handle_key(&KeyEvent {
            name: KeyName::Escape,
            char: None,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        });
        assert_eq!(sb.current_step, 0);
    }
}
