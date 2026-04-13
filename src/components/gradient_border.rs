//! GradientBorder component.

/// Border wrapper with simple ANSI gradient markers.
pub struct GradientBorder {
    pub text: String,
    pub width: usize,
    pub from_ansi: u8,
    pub to_ansi: u8,
    pub padding: usize,
    pub phase: f32,
    pub speed: f32,
    pub repeat_count: Option<u32>,
    pub cycle_index: u32,
    pub yoyo: bool,
}

impl GradientBorder {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            width: 22,
            from_ansi: 81,
            to_ansi: 201,
            padding: 1,
            phase: 0.0,
            speed: 0.06,
            repeat_count: Some(0),
            cycle_index: 0,
            yoyo: false,
        }
    }

    pub fn width(mut self, width: usize) -> Self {
        self.width = width.max(6);
        self
    }

    pub fn colors(mut self, from_ansi: u8, to_ansi: u8) -> Self {
        self.from_ansi = from_ansi;
        self.to_ansi = to_ansi;
        self
    }

    pub fn padding(mut self, padding: usize) -> Self {
        self.padding = padding;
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

    pub fn tick(mut self, delta: f32) -> Self {
        let step = (self.speed * delta).max(0.0);
        if self.yoyo && self.cycle_index % 2 == 1 {
            self.phase -= step;
            if self.phase < 0.0 {
                if self.can_advance_cycle() {
                    self.cycle_index = self.cycle_index.saturating_add(1);
                    self.phase = 0.0;
                } else {
                    self.phase = 0.0;
                }
            }
        } else {
            self.phase += step;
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
        let inner_width = self.width.saturating_sub(2);
        let top = format!(
            "{}{}{}",
            color_ansi(self.from_ansi),
            gradient_line('─', inner_width, self.from_ansi, self.to_ansi, self.phase),
            "\x1b[0m"
        );
        let bottom = format!(
            "{}{}{}",
            color_ansi(self.to_ansi),
            gradient_line(
                '─',
                inner_width,
                self.to_ansi,
                self.from_ansi,
                self.phase + 0.5
            ),
            "\x1b[0m"
        );
        let pad = " ".repeat(self.padding);
        let content = format!("{}{}{}", pad, self.text, pad);
        let visible = content.chars().count();
        let clipped: String = content.chars().take(inner_width).collect();
        let fill = inner_width.saturating_sub(visible.min(inner_width));
        format!(
            "{}{}{}\n│ {}{} │\n{}{}{}",
            color_ansi(self.from_ansi),
            "┌",
            format!("{}┐\x1b[0m", top),
            clipped,
            " ".repeat(fill),
            color_ansi(self.to_ansi),
            "└",
            format!("{}┘\x1b[0m", bottom),
        )
    }
}

fn color_ansi(ansi: u8) -> String {
    format!("\x1b[38;5;{}m", ansi)
}

fn gradient_line(ch: char, len: usize, from: u8, to: u8, phase: f32) -> String {
    if len == 0 {
        return String::new();
    }

    let mut out = String::new();
    for i in 0..len {
        let t = (((i as f32 / len as f32) + phase).fract()).clamp(0.0, 1.0);
        let ansi = (from as f32 + (to as f32 - from as f32) * t).round() as u8;
        out.push_str(&format!("\x1b[38;5;{}m{}", ansi, ch));
    }
    out.push_str("\x1b[0m");
    out
}

impl crate::reconciler::paint::Paint for GradientBorder {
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
    fn test_gradient_border_width() {
        let g = GradientBorder::new("x").width(10);
        let out = g.render();
        assert!(out.contains("┌"));
        assert!(out.contains("┐"));
    }

    #[test]
    fn test_gradient_border_tick_changes_phase() {
        let g = GradientBorder::new("x").phase(0.0).speed(0.5).tick(1.0);
        assert!(g.phase > 0.0);
    }

    #[test]
    fn test_gradient_border_repeat_limit_stops() {
        let g = GradientBorder::new("x")
            .phase(0.95)
            .speed(1.0)
            .repeat(0)
            .tick(0.1);
        assert_eq!(g.phase, 1.0);
    }
}
