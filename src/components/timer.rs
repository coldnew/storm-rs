//! Timer component.

/// Timer component for countdown rendering.
pub struct Timer {
    pub remaining_ms: u64,
    pub running: bool,
}

impl Timer {
    pub fn new(duration_ms: u64) -> Self {
        Self {
            remaining_ms: duration_ms,
            running: false,
        }
    }

    pub fn remaining_ms(mut self, remaining_ms: u64) -> Self {
        self.remaining_ms = remaining_ms;
        self
    }

    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }

    pub fn render(&self) -> String {
        let status = if self.running { "TIMER" } else { "PAUSED" };
        let total_secs = self.remaining_ms / 1000;
        let minutes = total_secs / 60;
        let seconds = total_secs % 60;
        format!("{} {:02}:{:02}", status, minutes, seconds)
    }
}

impl crate::reconciler::paint::Paint for Timer {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let status = if self.running { "TIMER" } else { "PAUSED" };
        let total_secs = self.remaining_ms / 1000;
        let minutes = total_secs / 60;
        let seconds = total_secs % 60;
        let time_str = format!("{:02}:{:02}", minutes, seconds);
        let status_fg = if self.running {
            crate::core::types::parse_color(Some("green".to_string()))
        } else {
            crate::core::types::parse_color(Some("yellow".to_string()))
        };
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            6,
            status,
            status_fg,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::BOLD,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x + 7,
            y,
            width.saturating_sub(7),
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
