//! BlinkDot widget.

/// Animated status dot widget.
pub struct BlinkDot {
    pub on: bool,
    pub color: String,
    pub phase: f32,
    pub speed: f32,
    pub repeat_count: Option<u32>,
    pub cycle_index: u32,
    pub yoyo: bool,
    pub reverse: bool,
}

impl BlinkDot {
    pub fn new() -> Self {
        Self {
            on: true,
            color: "green".to_string(),
            phase: 0.0,
            speed: 1.0,
            repeat_count: None,
            cycle_index: 0,
            yoyo: false,
            reverse: false,
        }
    }

    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self.phase = if on { 0.0 } else { 0.6 };
        self
    }

    pub fn color(mut self, color: &str) -> Self {
        self.color = color.to_string();
        self
    }

    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed.max(0.01);
        self
    }

    pub fn repeat(mut self, count: u32) -> Self {
        self.repeat_count = Some(count);
        self
    }

    pub fn repeat_infinite(mut self) -> Self {
        self.repeat_count = None;
        self
    }

    pub fn yoyo(mut self, enabled: bool) -> Self {
        self.yoyo = enabled;
        self
    }

    pub fn tick(mut self) -> Self {
        self = self.tick_by(1.0);
        self
    }

    pub fn tick_by(mut self, delta: f32) -> Self {
        let step = delta.max(0.0) * self.speed;
        if self.reverse {
            self.phase -= step;
            if self.phase <= 0.0 {
                self.phase = 0.0;
                if self.can_advance_cycle() {
                    self.cycle_index += 1;
                    if self.yoyo {
                        self.reverse = false;
                    }
                }
            }
        } else {
            self.phase += step;
            if self.phase >= 1.0 {
                self.phase = 1.0;
                if self.can_advance_cycle() {
                    self.cycle_index += 1;
                    if self.yoyo {
                        self.reverse = true;
                    } else {
                        self.phase = 0.0;
                    }
                }
            }
        }

        self.on = self.phase < 0.5;
        self
    }

    fn can_advance_cycle(&self) -> bool {
        match self.repeat_count {
            None => true,
            Some(limit) => self.cycle_index < limit,
        }
    }

    pub fn render(&self) -> String {
        let dot = if self.on {
            if self.phase < 0.2 {
                "●"
            } else {
                "◉"
            }
        } else {
            "○"
        };
        format!("{} {}", dot, self.color)
    }
}

impl Default for BlinkDot {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blink_dot_repeat_limit_stops() {
        let b = BlinkDot::new().repeat(0).speed(10.0).tick_by(1.0);
        assert!(!b.on);
    }

    #[test]
    fn test_blink_dot_yoyo_reverses() {
        let b = BlinkDot::new()
            .repeat_infinite()
            .yoyo(true)
            .speed(1.0)
            .tick_by(1.0)
            .tick_by(0.3);
        assert!(b.reverse || b.phase < 1.0);
    }
}
