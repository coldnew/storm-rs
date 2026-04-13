//! Animation scheduler for frame-based animations.

use crate::core::easing::{linear, EasingFunction};
use std::time::Instant;

/// Animation state.
pub struct Animation {
    pub id: String,
    pub start_value: f64,
    pub end_value: f64,
    pub duration_ms: u64,
    pub easing: EasingFunction,
    pub start_time: Instant,
    pub on_update: Option<Box<dyn Fn(f64) + Send + Sync>>,
    pub on_complete: Option<Box<dyn Fn() + Send + Sync>>,
    pub is_complete: bool,
}

impl std::fmt::Debug for Animation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Animation")
            .field("id", &self.id)
            .field("start_value", &self.start_value)
            .field("end_value", &self.end_value)
            .field("duration_ms", &self.duration_ms)
            .field("is_complete", &self.is_complete)
            .finish()
    }
}

impl Animation {
    pub fn new(id: String, start: f64, end: f64, duration_ms: u64) -> Self {
        Self {
            id,
            start_value: start,
            end_value: end,
            duration_ms,
            easing: linear,
            start_time: Instant::now(),
            on_update: None,
            on_complete: None,
            is_complete: false,
        }
    }

    pub fn with_easing(mut self, easing: EasingFunction) -> Self {
        self.easing = easing;
        self
    }

    pub fn on_update<F: Fn(f64) + Send + Sync + 'static>(mut self, f: F) -> Self {
        self.on_update = Some(Box::new(f));
        self
    }

    pub fn on_complete<F: Fn() + Send + Sync + 'static>(mut self, f: F) -> Self {
        self.on_complete = Some(Box::new(f));
        self
    }

    pub fn tick(&mut self) -> Option<f64> {
        if self.is_complete {
            return None;
        }

        let elapsed = self.start_time.elapsed().as_millis() as u64;
        let progress = (elapsed as f64 / self.duration_ms as f64).min(1.0);
        let eased = (self.easing)(progress);
        let value = self.start_value + (self.end_value - self.start_value) * eased;

        if let Some(ref cb) = self.on_update {
            cb(value);
        }

        if progress >= 1.0 {
            self.is_complete = true;
            if let Some(ref cb) = self.on_complete {
                cb();
            }
            Some(self.end_value)
        } else {
            Some(value)
        }
    }
}

/// Animation scheduler that manages multiple concurrent animations.
pub struct AnimationScheduler {
    animations: Vec<Animation>,
    running: bool,
}

impl AnimationScheduler {
    pub fn new() -> Self {
        Self {
            animations: Vec::new(),
            running: false,
        }
    }

    pub fn add(&mut self, anim: Animation) {
        self.animations.push(anim);
    }

    pub fn remove(&mut self, id: &str) {
        self.animations.retain(|a| a.id != id);
    }

    pub fn cancel_all(&mut self) {
        self.animations.clear();
    }

    pub fn tick(&mut self) -> Vec<(String, f64)> {
        let mut results = Vec::new();
        for anim in &mut self.animations {
            if let Some(value) = anim.tick() {
                results.push((anim.id.clone(), value));
            }
        }
        self.animations.retain(|a| !a.is_complete);
        results
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn start(&mut self) {
        self.running = true;
    }

    pub fn stop(&mut self) {
        self.running = false;
    }

    pub fn active_count(&self) -> usize {
        self.animations.len()
    }

    pub fn has_active(&self) -> bool {
        !self.animations.is_empty()
    }
}

impl Default for AnimationScheduler {
    fn default() -> Self {
        Self::new()
    }
}

/// Spring animation parameters.
#[derive(Debug, Clone)]
pub struct SpringConfig {
    pub stiffness: f64,
    pub damping: f64,
    pub mass: f64,
    pub rest_threshold: f64,
}

impl Default for SpringConfig {
    fn default() -> Self {
        Self {
            stiffness: 120.0,
            damping: 14.0,
            mass: 1.0,
            rest_threshold: 0.001,
        }
    }
}

/// Spring-based animation state.
pub struct SpringAnimation {
    pub id: String,
    pub value: f64,
    pub velocity: f64,
    pub target: f64,
    pub config: SpringConfig,
    pub is_complete: bool,
}

impl SpringAnimation {
    pub fn new(id: String, start: f64, target: f64) -> Self {
        Self {
            id,
            value: start,
            velocity: 0.0,
            target,
            config: SpringConfig::default(),
            is_complete: false,
        }
    }

    pub fn with_config(mut self, config: SpringConfig) -> Self {
        self.config = config;
        self
    }

    pub fn tick(&mut self, dt: f64) -> f64 {
        if self.is_complete {
            return self.value;
        }

        let displacement = self.value - self.target;
        let spring_force = -self.config.stiffness * displacement;
        let damping_force = -self.config.damping * self.velocity;
        let acceleration = (spring_force + damping_force) / self.config.mass;

        self.velocity += acceleration * dt;
        self.value += self.velocity * dt;

        if self.velocity.abs() < self.config.rest_threshold
            && (self.value - self.target).abs() < self.config.rest_threshold
        {
            self.value = self.target;
            self.velocity = 0.0;
            self.is_complete = true;
        }

        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_animation_completion() {
        let mut anim = Animation::new("test".to_string(), 0.0, 100.0, 100).with_easing(linear);

        std::thread::sleep(Duration::from_millis(110));
        let result = anim.tick();
        assert!(result.is_some());
        assert!(anim.is_complete);
    }

    #[test]
    fn test_animation_scheduler() {
        let mut scheduler = AnimationScheduler::new();
        scheduler.add(Animation::new("a".to_string(), 0.0, 100.0, 1000));
        scheduler.add(Animation::new("b".to_string(), 0.0, 200.0, 1000));

        assert_eq!(scheduler.active_count(), 2);

        let results = scheduler.tick();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_spring_animation() {
        let mut spring = SpringAnimation::new("test".to_string(), 0.0, 100.0);

        for _ in 0..1000 {
            spring.tick(0.016);
        }

        assert!((spring.value - 100.0).abs() < 1.0);
        assert!(spring.is_complete);
    }
}
