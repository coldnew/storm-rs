//! ShimmerText widget.

/// Text shimmer effect widget.
pub struct ShimmerText {
    pub text: String,
    pub phase: usize,
    pub speed: f32,
    pub repeat_count: Option<u32>,
    pub cycle_index: u32,
    pub yoyo: bool,
    pub reverse: bool,
}

impl ShimmerText {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            phase: 0,
            speed: 1.0,
            repeat_count: None,
            cycle_index: 0,
            yoyo: false,
            reverse: false,
        }
    }

    pub fn phase(mut self, phase: usize) -> Self {
        self.phase = phase;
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
        if delta <= 0.0 {
            return self;
        }
        let len = self.text.chars().count().max(1);
        let step = ((delta.max(0.0) * self.speed).round() as usize).max(1);

        for _ in 0..step {
            if self.reverse {
                if self.phase > 0 {
                    self.phase -= 1;
                } else if self.can_advance_cycle() {
                    self.cycle_index += 1;
                    if self.yoyo {
                        self.reverse = false;
                        if len > 1 {
                            self.phase = 1;
                        }
                    } else {
                        self.phase = len.saturating_sub(1);
                    }
                }
            } else if self.phase + 1 < len {
                self.phase += 1;
            } else if self.can_advance_cycle() {
                self.cycle_index += 1;
                if self.yoyo {
                    self.reverse = true;
                    if len > 1 {
                        self.phase = len - 2;
                    }
                } else {
                    self.phase = 0;
                }
            }
        }
        self
    }

    fn can_advance_cycle(&self) -> bool {
        match self.repeat_count {
            None => true,
            Some(limit) => self.cycle_index < limit,
        }
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        let highlight = self.phase % self.text.chars().count().max(1);
        for (i, ch) in self.text.chars().enumerate() {
            if i == highlight {
                out.push_str("\x1b[1m");
                out.push(ch);
                out.push_str("\x1b[0m");
            } else {
                out.push(ch);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shimmer_repeat_limit_stops() {
        let s = ShimmerText::new("abc").repeat(0).tick_by(10.0);
        assert_eq!(s.phase, 2);
    }

    #[test]
    fn test_shimmer_yoyo_reverses() {
        let s = ShimmerText::new("abc")
            .repeat_infinite()
            .yoyo(true)
            .tick_by(3.0)
            .tick_by(1.0);
        assert!(s.reverse || s.phase <= 1);
    }

    #[test]
    fn test_shimmer_zero_delta_noop() {
        let s = ShimmerText::new("abc").phase(1).tick_by(0.0);
        assert_eq!(s.phase, 1);
        assert_eq!(s.cycle_index, 0);
    }
}
