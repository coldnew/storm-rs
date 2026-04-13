//! Stopwatch component.

/// Stopwatch display component.
pub struct Stopwatch {
    pub elapsed_ms: u64,
    pub running: bool,
}

impl Stopwatch {
    pub fn new() -> Self {
        Self {
            elapsed_ms: 0,
            running: false,
        }
    }

    pub fn elapsed_ms(mut self, elapsed_ms: u64) -> Self {
        self.elapsed_ms = elapsed_ms;
        self
    }

    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }

    pub fn render(&self) -> String {
        let status = if self.running { "RUN" } else { "STOP" };
        format!("{} {}", status, format_ms(self.elapsed_ms))
    }
}

impl Default for Stopwatch {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::reconciler::paint::Paint for Stopwatch {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let status = if self.running { "RUN" } else { "STOP" };
        let time_str = format_ms(self.elapsed_ms);
        let status_fg = if self.running {
            crate::core::types::parse_color(Some("green".to_string()))
        } else {
            crate::core::types::parse_color(Some("yellow".to_string()))
        };
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            3,
            status,
            status_fg,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::BOLD,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x + 4,
            y,
            width.saturating_sub(4),
            &time_str,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}

fn format_ms(ms: u64) -> String {
    let total_secs = ms / 1000;
    let minutes = total_secs / 60;
    let seconds = total_secs % 60;
    let centis = (ms % 1000) / 10;
    format!("{:02}:{:02}.{:02}", minutes, seconds, centis)
}
