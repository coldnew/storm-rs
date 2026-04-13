//! Shadow component.

/// Shadow wraps text with a simple offset shadow line.
pub struct Shadow {
    pub text: String,
    pub offset_x: usize,
    pub offset_y: usize,
    pub shadow_ansi: u8,
    pub blur_steps: usize,
    pub drift_phase: f32,
    pub drift_range: usize,
    pub drift_speed: f32,
    pub repeat_count: Option<u32>,
    pub cycle_index: u32,
    pub yoyo: bool,
}

impl Shadow {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            offset_x: 1,
            offset_y: 1,
            shadow_ansi: 240,
            blur_steps: 2,
            drift_phase: 0.0,
            drift_range: 1,
            drift_speed: 0.12,
            repeat_count: Some(0),
            cycle_index: 0,
            yoyo: false,
        }
    }

    pub fn offset(mut self, x: usize, y: usize) -> Self {
        self.offset_x = x;
        self.offset_y = y;
        self
    }

    pub fn shadow_color(mut self, ansi: u8) -> Self {
        self.shadow_ansi = ansi;
        self
    }

    pub fn blur(mut self, blur_steps: usize) -> Self {
        self.blur_steps = blur_steps.max(1);
        self
    }

    pub fn drift(mut self, range: usize) -> Self {
        self.drift_range = range;
        self
    }

    pub fn drift_speed(mut self, speed: f32) -> Self {
        self.drift_speed = speed.max(0.0);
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

    pub fn phase(mut self, phase: f32) -> Self {
        self.drift_phase = phase.rem_euclid(1.0);
        self
    }

    pub fn tick(mut self, delta: f32) -> Self {
        let step = (delta * self.drift_speed).max(0.0);
        if self.yoyo && self.cycle_index % 2 == 1 {
            self.drift_phase -= step;
            if self.drift_phase < 0.0 {
                if self.can_advance_cycle() {
                    self.cycle_index = self.cycle_index.saturating_add(1);
                    self.drift_phase = 0.0;
                } else {
                    self.drift_phase = 0.0;
                }
            }
        } else {
            self.drift_phase += step;
            if self.drift_phase >= 1.0 {
                if self.can_advance_cycle() {
                    self.cycle_index = self.cycle_index.saturating_add(1);
                    self.drift_phase = self.drift_phase.rem_euclid(1.0);
                } else {
                    self.drift_phase = 1.0;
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
        let mut out = String::new();
        out.push_str(&self.text);

        let drift = ((self.drift_phase * std::f32::consts::TAU).sin().abs()
            * self.drift_range as f32)
            .round() as usize;

        for _ in 0..self.offset_y.max(1) {
            out.push('\n');
        }

        for step in 0..self.blur_steps {
            if step > 0 {
                out.push('\n');
            }
            let x = self.offset_x + drift + step;
            out.push_str(&" ".repeat(x));
            let ansi = self.shadow_ansi.saturating_sub((step as u8) * 4);
            out.push_str(&format!("\x1b[38;5;{}m{}\x1b[0m", ansi, self.text));
        }
        out
    }
}

impl crate::reconciler::paint::Paint for Shadow {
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
    fn test_shadow_offset() {
        let s = Shadow::new("abc").offset(2, 1);
        let out = s.render();
        assert!(out.contains("\n  "));
    }

    #[test]
    fn test_shadow_tick_changes_phase() {
        let s = Shadow::new("abc").phase(0.0).tick(1.0);
        assert!(s.drift_phase > 0.0);
    }

    #[test]
    fn test_shadow_repeat_limit_stops() {
        let s = Shadow::new("abc")
            .phase(0.95)
            .drift_speed(1.0)
            .repeat(0)
            .tick(0.2);
        assert_eq!(s.drift_phase, 1.0);
    }
}
