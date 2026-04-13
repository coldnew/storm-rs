//! Easing functions for animation interpolation.

/// Easing function type alias.
pub type EasingFunction = fn(f64) -> f64;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Easing {
    Linear,
    EaseInQuad,
    EaseOutQuad,
    EaseInOutQuad,
    EaseInCubic,
    EaseOutCubic,
    EaseInOutCubic,
    EaseInQuart,
    EaseOutQuart,
    EaseInOutQuart,
    EaseInExpo,
    EaseOutExpo,
    EaseInOutExpo,
    EaseInBack,
    EaseOutBack,
    EaseInOutBack,
    Spring,
}

impl Easing {
    pub fn to_fn(self) -> EasingFunction {
        match self {
            Easing::Linear => linear,
            Easing::EaseInQuad => ease_in_quad,
            Easing::EaseOutQuad => ease_out_quad,
            Easing::EaseInOutQuad => ease_in_out_quad,
            Easing::EaseInCubic => ease_in_cubic,
            Easing::EaseOutCubic => ease_out_cubic,
            Easing::EaseInOutCubic => ease_in_out_cubic,
            Easing::EaseInQuart => ease_in_quart,
            Easing::EaseOutQuart => ease_out_quart,
            Easing::EaseInOutQuart => ease_in_out_quart,
            Easing::EaseInExpo => ease_in_expo,
            Easing::EaseOutExpo => ease_out_expo,
            Easing::EaseInOutExpo => ease_in_out_expo,
            Easing::EaseInBack => ease_in_back,
            Easing::EaseOutBack => ease_out_back,
            Easing::EaseInOutBack => ease_in_out_back,
            Easing::Spring => spring,
        }
    }
}

pub fn linear(t: f64) -> f64 {
    t
}

pub fn ease_in_quad(t: f64) -> f64 {
    t * t
}

pub fn ease_out_quad(t: f64) -> f64 {
    t * (2.0 - t)
}

pub fn ease_in_out_quad(t: f64) -> f64 {
    if t < 0.5 {
        2.0 * t * t
    } else {
        -1.0 + (4.0 - 2.0 * t) * t
    }
}

pub fn ease_in_cubic(t: f64) -> f64 {
    t * t * t
}

pub fn ease_out_cubic(t: f64) -> f64 {
    let t = t - 1.0;
    t * t * t + 1.0
}

pub fn ease_in_out_cubic(t: f64) -> f64 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        let t = t - 1.0;
        4.0 * t * t * t + 1.0
    }
}

pub fn ease_in_quart(t: f64) -> f64 {
    t * t * t * t
}

pub fn ease_out_quart(t: f64) -> f64 {
    let t = t - 1.0;
    1.0 - t * t * t * t
}

pub fn ease_in_out_quart(t: f64) -> f64 {
    if t < 0.5 {
        8.0 * t * t * t * t
    } else {
        let t = t - 1.0;
        1.0 - 8.0 * t * t * t * t
    }
}

pub fn ease_in_expo(t: f64) -> f64 {
    if t == 0.0 {
        0.0
    } else {
        2.0f64.powf(10.0 * (t - 1.0))
    }
}

pub fn ease_out_expo(t: f64) -> f64 {
    if t == 1.0 {
        1.0
    } else {
        1.0 - 2.0f64.powf(-10.0 * t)
    }
}

pub fn ease_in_out_expo(t: f64) -> f64 {
    if t == 0.0 || t == 1.0 {
        return t;
    }
    if t < 0.5 {
        0.5 * 2.0f64.powf(20.0 * t - 10.0)
    } else {
        0.5 * (2.0 - 2.0f64.powf(-20.0 * t + 10.0))
    }
}

const OVERSHOOT: f64 = 1.70158;

pub fn ease_in_back(t: f64) -> f64 {
    let s = OVERSHOOT;
    t * t * ((s + 1.0) * t - s)
}

pub fn ease_out_back(t: f64) -> f64 {
    let s = OVERSHOOT;
    let t = t - 1.0;
    t * t * ((s + 1.0) * t + s) + 1.0
}

pub fn ease_in_out_back(t: f64) -> f64 {
    let s = OVERSHOOT * 1.525;
    if t < 0.5 {
        let t = t * 2.0;
        0.5 * t * t * ((s + 1.0) * t - s)
    } else {
        let t = t * 2.0 - 2.0;
        0.5 * (t * t * ((s + 1.0) * t + s) + 2.0)
    }
}

/// Spring easing with configurable stiffness and damping.
pub fn spring(t: f64) -> f64 {
    let stiffness: f64 = 120.0;
    let damping: f64 = 14.0;
    let mass: f64 = 1.0;

    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }

    let omega = (stiffness / mass).sqrt();
    let zeta = damping / (2.0 * (stiffness * mass).sqrt());

    if zeta < 1.0 {
        let omega_d = omega * (1.0 - zeta * zeta).sqrt();
        1.0 - (-zeta * omega * t as f64).exp() * (omega_d * t as f64).cos()
    } else {
        1.0 - (-omega * t as f64).exp() * (1.0 + omega * t as f64)
    }
}

/// Interpolate between two values using an easing function.
pub fn interpolate(start: f64, end: f64, t: f64, easing: EasingFunction) -> f64 {
    let t = t.clamp(0.0, 1.0);
    start + (end - start) * easing(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linear() {
        assert!((linear(0.0) - 0.0).abs() < f64::EPSILON);
        assert!((linear(0.5) - 0.5).abs() < f64::EPSILON);
        assert!((linear(1.0) - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_ease_in_quad() {
        assert!((ease_in_quad(0.0) - 0.0).abs() < f64::EPSILON);
        assert!((ease_in_quad(0.5) - 0.25).abs() < f64::EPSILON);
        assert!((ease_in_quad(1.0) - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_ease_out_quad() {
        assert!((ease_out_quad(0.0) - 0.0).abs() < f64::EPSILON);
        assert!((ease_out_quad(1.0) - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_interpolate() {
        let result = interpolate(0.0, 100.0, 0.5, linear);
        assert!((result - 50.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_spring_bounds() {
        assert!((spring(0.0) - 0.0).abs() < f64::EPSILON);
        assert!((spring(1.0) - 1.0).abs() < f64::EPSILON);
    }
}
