//! Animation utilities.

use std::time::Duration;

/// Animation options.
#[derive(Debug, Clone)]
pub struct AnimationOptions {
    pub duration: Duration,
    pub delay: Duration,
    pub easing: EasingFunction,
    pub repeat: bool,
    pub reverse: bool,
}

impl Default for AnimationOptions {
    fn default() -> Self {
        Self {
            duration: Duration::from_millis(300),
            delay: Duration::ZERO,
            easing: EasingFunction::Linear,
            repeat: false,
            reverse: false,
        }
    }
}

/// Easing function types.
#[derive(Debug, Clone, Copy)]
pub enum EasingFunction {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    Bounce,
}

impl EasingFunction {
    pub fn apply(self, t: f32) -> f32 {
        match self {
            EasingFunction::Linear => t,
            EasingFunction::EaseIn => t * t,
            EasingFunction::EaseOut => t * (2.0 - t),
            EasingFunction::EaseInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    -1.0 + (4.0 - 2.0 * t) * t
                }
            }
            EasingFunction::Bounce => {
                if t < 1.0 / 2.75 {
                    7.5625 * t * t
                } else if t < 2.0 / 2.75 {
                    let t = t - 1.5 / 2.75;
                    7.5625 * t * t + 0.75
                } else if t < 2.5 / 2.75 {
                    let t = t - 2.25 / 2.75;
                    7.5625 * t * t + 0.9375
                } else {
                    let t = t - 2.625 / 2.75;
                    7.5625 * t * t + 0.984375
                }
            }
        }
    }
}

/// Animate a value from start to end over time.
pub fn animate(start: f32, end: f32, progress: f32, easing: EasingFunction) -> f32 {
    let t = easing.apply(progress.clamp(0.0, 1.0));
    start + (end - start) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linear_easing() {
        assert!((EasingFunction::Linear.apply(0.5) - 0.5).abs() < 0.001);
    }

    #[test]
    fn test_ease_in() {
        let result = EasingFunction::EaseIn.apply(0.5);
        assert!((result - 0.25).abs() < 0.001);
    }

    #[test]
    fn test_ease_out() {
        let result = EasingFunction::EaseOut.apply(0.5);
        assert!((result - 0.75).abs() < 0.001);
    }

    #[test]
    fn test_animate() {
        let result = animate(0.0, 100.0, 0.5, EasingFunction::Linear);
        assert!((result - 50.0).abs() < 0.001);
    }
}
