//! GradientProgress component.

/// Gradient palette for filled sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressPalette {
    GreenToRed,
    BlueToMagenta,
    Mono,
}

/// Progress bar with coarse gradient fill.
pub struct GradientProgress {
    pub start_value: f64,
    pub value: f64,
    pub target_value: f64,
    pub max: f64,
    pub width: usize,
    pub show_percentage: bool,
    pub palette: ProgressPalette,
    pub speed: f64,
    pub repeat_count: Option<u32>,
    pub cycle_index: u32,
    pub yoyo: bool,
}

impl GradientProgress {
    pub fn new(value: f64, max: f64) -> Self {
        Self {
            start_value: value,
            value,
            target_value: value,
            max: max.max(1.0),
            width: 24,
            show_percentage: true,
            palette: ProgressPalette::GreenToRed,
            speed: 1.0,
            repeat_count: Some(0),
            cycle_index: 0,
            yoyo: false,
        }
    }

    pub fn width(mut self, width: usize) -> Self {
        self.width = width.max(1);
        self
    }

    pub fn target(mut self, target: f64) -> Self {
        self.target_value = target.clamp(0.0, self.max);
        self
    }

    pub fn speed(mut self, speed: f64) -> Self {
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

    pub fn palette(mut self, palette: ProgressPalette) -> Self {
        self.palette = palette;
        self
    }

    pub fn show_percentage(mut self, show: bool) -> Self {
        self.show_percentage = show;
        self
    }

    pub fn tick(mut self, lerp_factor: f64) -> Self {
        let t = (lerp_factor * self.speed).clamp(0.0, 1.0);
        self.value = self.value + (self.target_value - self.value) * t;

        if (self.value - self.target_value).abs() <= 0.001 {
            self.value = self.target_value;
            if self.can_advance_cycle() {
                self.cycle_index = self.cycle_index.saturating_add(1);
                if self.yoyo {
                    std::mem::swap(&mut self.start_value, &mut self.target_value);
                    self.value = self.start_value;
                } else {
                    self.value = self.start_value;
                }
            }
        }
        self
    }

    fn can_advance_cycle(&self) -> bool {
        match self.repeat_count {
            None => true,
            Some(max) => self.cycle_index < max,
        }
    }

    fn color_for(&self, t: f64) -> &'static str {
        match self.palette {
            ProgressPalette::GreenToRed => {
                if t < 0.33 {
                    "\x1b[32m"
                } else if t < 0.66 {
                    "\x1b[33m"
                } else {
                    "\x1b[31m"
                }
            }
            ProgressPalette::BlueToMagenta => {
                if t < 0.5 {
                    "\x1b[34m"
                } else {
                    "\x1b[35m"
                }
            }
            ProgressPalette::Mono => "\x1b[37m",
        }
    }

    pub fn render(&self) -> String {
        let ratio = (self.value / self.max).clamp(0.0, 1.0);
        let filled = (ratio * self.width as f64).round() as usize;
        let mut out = String::new();
        out.push('[');
        for i in 0..self.width {
            if i < filled {
                let t = i as f64 / self.width as f64;
                let color = self.color_for(t);
                out.push_str(color);
                out.push('█');
                out.push_str("\x1b[0m");
            } else {
                out.push('░');
            }
        }
        out.push(']');
        if self.show_percentage {
            out.push_str(&format!(" {:>3}%", (ratio * 100.0).round() as usize));
        }
        out
    }
}

impl crate::reconciler::paint::Paint for GradientProgress {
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
    fn test_gradient_progress_tick_towards_target() {
        let g = GradientProgress::new(0.0, 100.0).target(100.0).tick(0.5);
        assert!(g.value > 0.0 && g.value < 100.0);
    }

    #[test]
    fn test_gradient_progress_hide_percentage() {
        let g = GradientProgress::new(50.0, 100.0).show_percentage(false);
        assert!(!g.render().contains('%'));
    }

    #[test]
    fn test_gradient_progress_repeat_limit_stops() {
        let g = GradientProgress::new(0.0, 100.0)
            .target(100.0)
            .repeat(0)
            .tick(1.0)
            .tick(1.0);
        assert!((g.value - 100.0).abs() < 0.01);
    }

    #[test]
    fn test_gradient_progress_yoyo_swaps_targets() {
        let g = GradientProgress::new(0.0, 100.0)
            .target(100.0)
            .repeat_infinite()
            .yoyo(true)
            .tick(1.0);
        assert!(g.target_value < g.start_value);
    }
}
