//! Gradient component.

/// Gradient direction for interpolation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GradientDirection {
    LeftToRight,
    RightToLeft,
}

/// Gradient text component across two ANSI colors.
pub struct Gradient {
    pub text: String,
    pub from_ansi: u8,
    pub to_ansi: u8,
    pub direction: GradientDirection,
    pub phase: f32,
    pub speed: f32,
    pub repeat_count: Option<u32>,
    pub cycle_index: u32,
    pub yoyo: bool,
}

impl Gradient {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            from_ansi: 81,
            to_ansi: 201,
            direction: GradientDirection::LeftToRight,
            phase: 0.0,
            speed: 0.08,
            repeat_count: Some(0),
            cycle_index: 0,
            yoyo: false,
        }
    }

    pub fn colors(mut self, from_ansi: u8, to_ansi: u8) -> Self {
        self.from_ansi = from_ansi;
        self.to_ansi = to_ansi;
        self
    }

    pub fn direction(mut self, direction: GradientDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn phase(mut self, phase: f32) -> Self {
        self.phase = phase.rem_euclid(1.0);
        self
    }

    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed.max(0.0);
        self
    }

    pub fn repeat(mut self, repeat_count: u32) -> Self {
        self.repeat_count = Some(repeat_count);
        self
    }

    pub fn repeat_infinite(mut self, enabled: bool) -> Self {
        self.repeat_count = if enabled { None } else { Some(0) };
        self
    }

    pub fn yoyo(mut self, yoyo: bool) -> Self {
        self.yoyo = yoyo;
        self
    }

    pub fn tick(mut self, delta_phase: f32) -> Self {
        let delta = (delta_phase * self.speed).max(0.0);
        if self.yoyo && self.cycle_index % 2 == 1 {
            self.phase -= delta;
            if self.phase < 0.0 {
                if self.can_advance_cycle() {
                    self.cycle_index = self.cycle_index.saturating_add(1);
                    self.phase = 0.0;
                } else {
                    self.phase = 0.0;
                }
            }
        } else {
            self.phase += delta;
            if self.phase >= 1.0 {
                if self.can_advance_cycle() {
                    self.cycle_index = self.cycle_index.saturating_add(1);
                    self.phase = self.phase.rem_euclid(1.0);
                } else {
                    self.phase = 1.0;
                }
            }
        }
        self
    }

    fn can_advance_cycle(&self) -> bool {
        match self.repeat_count {
            Some(r) => self.cycle_index < r,
            None => true,
        }
    }

    pub fn render(&self) -> String {
        let chars: Vec<char> = self.text.chars().collect();
        let n = chars.len().max(1);
        let mut out = String::new();
        for (i, ch) in chars.iter().enumerate() {
            let mut t = if n <= 1 {
                0.0
            } else {
                i as f32 / (n - 1) as f32
            };
            if self.direction == GradientDirection::RightToLeft {
                t = 1.0 - t;
            }
            t = (t + self.phase).rem_euclid(1.0);
            let c = self.from_ansi as f32 + (self.to_ansi as f32 - self.from_ansi as f32) * t;
            out.push_str(&format!("\x1b[38;5;{}m{}", c.round() as u8, ch));
        }
        out.push_str("\x1b[0m");
        out
    }
}

impl crate::reconciler::paint::Paint for Gradient {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let rendered = self.render();
        let plain = strip_ansi(&rendered);
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            width,
            &plain,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        let rendered = self.render();
        let plain = strip_ansi(&rendered);
        plain.lines().count().max(1)
    }
}

fn strip_ansi(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            i += 2;
            while i < bytes.len() && !bytes[i].is_ascii_alphabetic() {
                i += 1;
            }
            if i < bytes.len() {
                i += 1;
            }
        } else {
            result.push(bytes[i] as char);
            i += 1;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gradient_render_contains_reset() {
        let g = Gradient::new("abc").colors(10, 20);
        let out = g.render();
        assert!(out.contains("\x1b[0m"));
    }

    #[test]
    fn test_gradient_phase_tick() {
        let g = Gradient::new("abc").phase(0.9).speed(1.0).tick(0.3);
        assert!(g.phase >= 0.0 && g.phase <= 1.0);
    }

    #[test]
    fn test_gradient_repeat_limit_stops() {
        let g = Gradient::new("abc")
            .phase(0.9)
            .speed(1.0)
            .repeat(0)
            .tick(0.2);
        assert_eq!(g.phase, 1.0);
    }
}
