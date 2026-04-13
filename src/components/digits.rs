//! Digits component.

/// Digit rendering style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DigitsStyle {
    Outline,
    Block,
}

/// Big digit-style display.
pub struct Digits {
    pub value: String,
    pub style: DigitsStyle,
    pub blink_colon: bool,
    pub colon_visible: bool,
    pub blink_phase: f32,
    pub blink_speed: f32,
    pub repeat_count: Option<u32>,
    pub cycle_index: u32,
    pub yoyo: bool,
    pub reverse: bool,
}

impl Digits {
    pub fn new(value: &str) -> Self {
        Self {
            value: value.to_string(),
            style: DigitsStyle::Outline,
            blink_colon: false,
            colon_visible: true,
            blink_phase: 0.0,
            blink_speed: 1.0,
            repeat_count: Some(0),
            cycle_index: 0,
            yoyo: false,
            reverse: false,
        }
    }

    pub fn style(mut self, style: DigitsStyle) -> Self {
        self.style = style;
        self
    }

    pub fn blink_colon(mut self, blink: bool) -> Self {
        self.blink_colon = blink;
        self
    }

    pub fn tick(mut self) -> Self {
        self = self.tick_by(1.0);
        self
    }

    pub fn blink_speed(mut self, speed: f32) -> Self {
        self.blink_speed = speed.max(0.01);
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

    pub fn tick_by(mut self, delta: f32) -> Self {
        if !self.blink_colon {
            return self;
        }

        let mut remaining = (delta.max(0.0) * self.blink_speed).max(0.0);
        while remaining > 0.0 {
            let step = remaining.min(1.0);
            remaining -= step;

            if !self.reverse {
                self.blink_phase += step;
                if self.blink_phase >= 1.0 {
                    self.blink_phase = 1.0;
                    if self.can_advance_cycle() {
                        self.cycle_index = self.cycle_index.saturating_add(1);
                        if self.yoyo {
                            self.reverse = true;
                        } else {
                            self.blink_phase = 0.0;
                        }
                    }
                }
            } else {
                self.blink_phase -= step;
                if self.blink_phase <= 0.0 {
                    self.blink_phase = 0.0;
                    if self.can_advance_cycle() {
                        self.cycle_index = self.cycle_index.saturating_add(1);
                        if self.yoyo {
                            self.reverse = false;
                        } else {
                            self.blink_phase = 1.0;
                        }
                    }
                }
            }
        }

        self.colon_visible = self.blink_phase < 0.5;
        self
    }

    fn can_advance_cycle(&self) -> bool {
        match self.repeat_count {
            None => true,
            Some(max) => self.cycle_index < max,
        }
    }

    pub fn render(&self) -> String {
        let mut top = String::new();
        let mut mid = String::new();
        let mut bot = String::new();
        for ch in self.value.chars() {
            let ch = if self.blink_colon && !self.colon_visible && ch == ':' {
                ' '
            } else {
                ch
            };
            let (t, m, b) = glyph(ch, self.style);
            top.push_str(t);
            top.push(' ');
            mid.push_str(m);
            mid.push(' ');
            bot.push_str(b);
            bot.push(' ');
        }
        format!("{}\n{}\n{}", top.trim_end(), mid.trim_end(), bot.trim_end())
    }
}

fn glyph(ch: char, style: DigitsStyle) -> (&'static str, &'static str, &'static str) {
    match style {
        DigitsStyle::Outline => match ch {
            '0' => ("┌─┐", "│ │", "└─┘"),
            '1' => (" ┐ ", " │ ", " ┴ "),
            '2' => ("┌─┐", " ─┤", "└─ "),
            '3' => ("┌─┐", " ─┤", "└─┘"),
            '4' => ("┬ ┬", "└─┤", "  ┴"),
            '5' => ("┌─ ", "└─┐", "└─┘"),
            '6' => ("┌─ ", "├─┐", "└─┘"),
            '7' => ("┌─┐", "  │", "  ┴"),
            '8' => ("┌─┐", "├─┤", "└─┘"),
            '9' => ("┌─┐", "└─┤", "  ┴"),
            ':' => ("   ", " • ", " • "),
            _ => ("   ", " ? ", "   "),
        },
        DigitsStyle::Block => match ch {
            '0' => ("███", "█ █", "███"),
            '1' => (" ██", "  █", "███"),
            '2' => ("███", " ██", "██ "),
            '3' => ("███", " ██", "███"),
            '4' => ("█ █", "███", "  █"),
            '5' => ("██ ", "███", " ██"),
            '6' => ("██ ", "███", "███"),
            '7' => ("███", "  █", "  █"),
            '8' => ("███", "███", "███"),
            '9' => ("███", "███", "  █"),
            ':' => ("   ", " █ ", " █ "),
            _ => ("   ", " ? ", "   "),
        },
    }
}

impl crate::reconciler::paint::Paint for Digits {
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
    fn test_digits_block_style() {
        let d = Digits::new("12").style(DigitsStyle::Block);
        assert!(d.render().contains("█"));
    }

    #[test]
    fn test_digits_blink_colon_tick() {
        let d = Digits::new("12:34").blink_colon(true).tick();
        assert!(!d.colon_visible);
    }

    #[test]
    fn test_digits_repeat_limit_stops() {
        let d = Digits::new("12:34")
            .blink_colon(true)
            .repeat(0)
            .tick_by(4.0);
        assert!(!d.colon_visible);
    }

    #[test]
    fn test_digits_yoyo_reverses_direction() {
        let d = Digits::new("12:34")
            .blink_colon(true)
            .repeat_infinite()
            .yoyo(true)
            .tick_by(1.2);
        assert!(d.reverse);
    }
}
