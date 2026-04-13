//! Animation hook - manages animation state and transitions.

use crate::core::easing::{ease_in_out_quad, EasingFunction};
use std::time::Instant;

/// Animation state.
#[derive(Debug, Clone)]
pub struct AnimationState {
    pub value: f64,
    pub target: f64,
    pub is_running: bool,
    pub progress: f64,
    pub duration_ms: u64,
}

/// Animation hook for managing animations.
pub struct AnimationHook {
    state: AnimationState,
    start_value: f64,
    easing: EasingFunction,
    start_time: Option<Instant>,
}

impl AnimationHook {
    pub fn new(initial: f64) -> Self {
        Self {
            state: AnimationState {
                value: initial,
                target: initial,
                is_running: false,
                progress: 0.0,
                duration_ms: 300,
            },
            start_value: initial,
            easing: ease_in_out_quad,
            start_time: None,
        }
    }

    pub fn animate_to(&mut self, target: f64, duration_ms: u64) {
        self.start_value = self.state.value;
        self.state.target = target;
        self.state.is_running = true;
        self.state.progress = 0.0;
        self.state.duration_ms = duration_ms;
        self.start_time = Some(Instant::now());
    }

    pub fn tick(&mut self) -> f64 {
        if !self.state.is_running {
            return self.state.value;
        }

        if let Some(start) = self.start_time {
            let elapsed = start.elapsed().as_millis() as u64;
            let progress = (elapsed as f64 / self.state.duration_ms as f64).min(1.0);
            self.state.progress = progress;

            let eased = (self.easing)(progress);
            self.state.value = self.start_value + (self.state.target - self.start_value) * eased;

            if progress >= 1.0 {
                self.state.is_running = false;
                self.state.value = self.state.target;
            }
        }

        self.state.value
    }

    pub fn stop(&mut self) {
        self.state.is_running = false;
    }

    pub fn state(&self) -> &AnimationState {
        &self.state
    }

    pub fn set_easing(&mut self, easing: EasingFunction) {
        self.easing = easing;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_animation_creation() {
        let hook = AnimationHook::new(0.0);
        assert_eq!(hook.state().value, 0.0);
        assert!(!hook.state().is_running);
    }

    #[test]
    fn test_animation_tick() {
        let mut hook = AnimationHook::new(0.0);
        hook.animate_to(100.0, 100);
        assert!(hook.state().is_running);

        // Tick should update value
        let value = hook.tick();
        assert!(value >= 0.0 && value <= 100.0);
    }

    #[test]
    fn test_animation_stop() {
        let mut hook = AnimationHook::new(0.0);
        hook.animate_to(100.0, 1000);
        hook.stop();
        assert!(!hook.state().is_running);
    }
}
