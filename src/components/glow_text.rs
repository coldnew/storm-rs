//! GlowText component.

/// Text with a simple glow-like ANSI style.
pub struct GlowText {
    pub text: String,
    pub base_ansi: u8,
    pub intensity: f32,
    pub pulse_phase: f32,
    pub duration_ms: u64,
    pub elapsed_ms: u64,
    pub loop_pulse: bool,
    pub repeat_count: Option<u32>,
    pub cycle_index: u32,
    pub yoyo: bool,
}

impl GlowText {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            base_ansi: 45,
            intensity: 0.7,
            pulse_phase: 0.0,
            duration_ms: 1000,
            elapsed_ms: 0,
            loop_pulse: true,
            repeat_count: None,
            cycle_index: 0,
            yoyo: false,
        }
    }

    pub fn color(mut self, ansi: u8) -> Self {
        self.base_ansi = ansi;
        self
    }

    pub fn intensity(mut self, intensity: f32) -> Self {
        self.intensity = intensity.clamp(0.0, 1.0);
        self
    }

    pub fn pulse_phase(mut self, phase: f32) -> Self {
        self.pulse_phase = phase.rem_euclid(1.0);
        self
    }

    pub fn tick(mut self, delta_phase: f32) -> Self {
        self.pulse_phase = (self.pulse_phase + delta_phase).rem_euclid(1.0);
        self
    }

    pub fn duration(mut self, duration_ms: u64) -> Self {
        self.duration_ms = duration_ms.max(1);
        self
    }

    pub fn loop_pulse(mut self, enabled: bool) -> Self {
        self.loop_pulse = enabled;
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

    pub fn yoyo(mut self, enabled: bool) -> Self {
        self.yoyo = enabled;
        self
    }

    pub fn tick_ms(mut self, delta_ms: u64) -> Self {
        let mut remaining = delta_ms;
        while remaining > 0 {
            let left = self.duration_ms.saturating_sub(self.elapsed_ms);
            if remaining < left {
                self.elapsed_ms += remaining;
                break;
            }

            self.elapsed_ms = self.duration_ms;
            remaining -= left;

            if self.loop_pulse && self.can_advance_cycle() {
                self.cycle_index = self.cycle_index.saturating_add(1);
                self.elapsed_ms = 0;
            } else {
                break;
            }
        }

        let mut phase = self.elapsed_ms as f32 / self.duration_ms as f32;
        if self.yoyo && self.cycle_index % 2 == 1 {
            phase = 1.0 - phase;
        }
        self.pulse_phase = phase;
        self
    }

    fn can_advance_cycle(&self) -> bool {
        match self.repeat_count {
            Some(r) => self.cycle_index < r,
            None => true,
        }
    }

    pub fn render(&self) -> String {
        let pulse = (self.pulse_phase * std::f32::consts::TAU).sin() * 0.5 + 0.5;
        let boost = ((self.intensity * pulse) * 20.0).round() as i16;
        let ansi = (self.base_ansi as i16 + boost).clamp(16, 255) as u8;
        format!("\x1b[1;38;5;{}m{}\x1b[0m", ansi, self.text)
    }
}

impl crate::reconciler::paint::Paint for GlowText {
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
    fn test_glow_text_render() {
        let glow = GlowText::new("hello")
            .color(33)
            .intensity(0.8)
            .pulse_phase(0.2);
        let out = glow.render();
        assert!(out.contains("hello"));
        assert!(out.contains("\x1b[1;38;5;"));
    }

    #[test]
    fn test_glow_text_tick_ms_loops() {
        let glow = GlowText::new("x").duration(100).tick_ms(250);
        assert!(glow.pulse_phase > 0.4 && glow.pulse_phase < 0.6);
    }

    #[test]
    fn test_glow_text_repeat_limit_stops() {
        let glow = GlowText::new("x").duration(100).repeat(1).tick_ms(250);
        assert_eq!(glow.cycle_index, 1);
    }

    #[test]
    fn test_glow_text_yoyo_reverses() {
        let glow = GlowText::new("x")
            .duration(100)
            .repeat(2)
            .yoyo(true)
            .tick_ms(150);
        assert_eq!(glow.cycle_index, 1);
        assert!(glow.pulse_phase < 0.6);
    }
}
