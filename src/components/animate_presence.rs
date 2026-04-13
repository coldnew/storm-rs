//! AnimatePresence component.

use crate::core::easing::Easing;

/// Presence mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresenceMode {
    Sync,
    Wait,
}

/// Presence lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresenceState {
    Entering,
    Present,
    Exiting,
    Absent,
}

/// AnimatePresence helper for enter/exit state tracking.
pub struct AnimatePresence {
    pub is_present: bool,
    pub enter_label: String,
    pub exit_label: String,
    pub state: PresenceState,
    pub duration_ms: u64,
    pub elapsed_ms: u64,
    pub mode: PresenceMode,
    pub pending_present: Option<bool>,
    pub easing: Easing,
    pub loop_presence: bool,
    pub repeat_count: Option<u32>,
    pub cycle_index: u32,
    pub yoyo: bool,
    pub speed: f32,
}

impl AnimatePresence {
    pub fn new() -> Self {
        Self {
            is_present: true,
            enter_label: "enter".to_string(),
            exit_label: "exit".to_string(),
            state: PresenceState::Present,
            duration_ms: 200,
            elapsed_ms: 200,
            mode: PresenceMode::Sync,
            pending_present: None,
            easing: Easing::EaseInOutQuad,
            loop_presence: false,
            repeat_count: Some(0),
            cycle_index: 0,
            yoyo: false,
            speed: 1.0,
        }
    }

    pub fn present(mut self, present: bool) -> Self {
        if present != self.is_present {
            if self.mode == PresenceMode::Wait && self.state == PresenceState::Exiting && present {
                self.pending_present = Some(true);
                return self;
            }
            self.state = if present {
                PresenceState::Entering
            } else {
                PresenceState::Exiting
            };
            self.elapsed_ms = 0;
        }
        self.is_present = present;
        self
    }

    pub fn labels(mut self, enter: &str, exit: &str) -> Self {
        self.enter_label = enter.to_string();
        self.exit_label = exit.to_string();
        self
    }

    pub fn duration(mut self, duration_ms: u64) -> Self {
        self.duration_ms = duration_ms.max(1);
        self
    }

    pub fn mode(mut self, mode: PresenceMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }

    pub fn tick(mut self, delta_ms: u64) -> Self {
        let scaled = ((delta_ms as f32) * self.speed).round().max(0.0) as u64;
        self.elapsed_ms = self.elapsed_ms.saturating_add(scaled).min(self.duration_ms);
        if self.elapsed_ms >= self.duration_ms {
            self.state = if self.is_present {
                PresenceState::Present
            } else {
                PresenceState::Absent
            };
            if self.mode == PresenceMode::Wait && self.state == PresenceState::Absent {
                if let Some(next) = self.pending_present.take() {
                    self.is_present = next;
                    self.state = PresenceState::Entering;
                    self.elapsed_ms = 0;
                }
            } else if self.loop_presence && self.can_advance_cycle() {
                self.cycle_index = self.cycle_index.saturating_add(1);
                self.is_present = !self.is_present;
                self.state = if self.is_present {
                    PresenceState::Entering
                } else {
                    PresenceState::Exiting
                };
                self.elapsed_ms = 0;
            }
        }
        self
    }

    pub fn tick_by(mut self, delta: f32) -> Self {
        let scaled = ((self.duration_ms as f32) * delta.max(0.0)).round() as u64;
        self = self.tick(scaled);
        self
    }

    pub fn loop_presence(mut self, enabled: bool) -> Self {
        self.loop_presence = enabled;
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

    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed.max(0.01);
        self
    }

    fn can_advance_cycle(&self) -> bool {
        match self.repeat_count {
            Some(r) => self.cycle_index < r,
            None => true,
        }
    }

    pub fn progress(&self) -> f32 {
        let linear = (self.elapsed_ms as f64 / self.duration_ms as f64).clamp(0.0, 1.0);
        let mut eased = (self.easing.to_fn())(linear).clamp(0.0, 1.0) as f32;
        if self.yoyo && self.cycle_index % 2 == 1 {
            eased = 1.0 - eased;
        }
        eased
    }

    pub fn render(&self) -> String {
        match self.state {
            PresenceState::Entering => {
                format!("[{} {:.0}%]", self.enter_label, self.progress() * 100.0)
            }
            PresenceState::Present => format!("[{}]", self.enter_label),
            PresenceState::Exiting => {
                format!("[{} {:.0}%]", self.exit_label, self.progress() * 100.0)
            }
            PresenceState::Absent => format!("[{}]", self.exit_label),
        }
    }
}

impl Default for AnimatePresence {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::reconciler::paint::Paint for AnimatePresence {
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
    fn test_animate_presence_enter_to_present() {
        let ap = AnimatePresence::new()
            .present(false)
            .present(true)
            .duration(100)
            .tick(100);
        assert_eq!(ap.state, PresenceState::Present);
    }

    #[test]
    fn test_animate_presence_exit_to_absent() {
        let ap = AnimatePresence::new().present(false).duration(50).tick(50);
        assert_eq!(ap.state, PresenceState::Absent);
    }

    #[test]
    fn test_animate_presence_wait_mode_queues_enter() {
        let ap = AnimatePresence::new()
            .mode(PresenceMode::Wait)
            .present(false)
            .present(true)
            .duration(50)
            .tick(50);
        assert_eq!(ap.state, PresenceState::Entering);
    }

    #[test]
    fn test_animate_presence_loop_cycles() {
        let ap = AnimatePresence::new()
            .present(false)
            .duration(50)
            .loop_presence(true)
            .repeat(2)
            .tick(50);
        assert_eq!(ap.cycle_index, 1);
        assert_eq!(ap.state, PresenceState::Entering);
    }

    #[test]
    fn test_animate_presence_yoyo_progress() {
        let ap = AnimatePresence::new()
            .present(false)
            .duration(100)
            .loop_presence(true)
            .repeat(2)
            .yoyo(true)
            .tick(100)
            .tick(25);
        assert_eq!(ap.cycle_index, 1);
        assert!(ap.progress() > 0.8);
    }

    #[test]
    fn test_animate_presence_tick_by() {
        let ap = AnimatePresence::new()
            .duration(200)
            .present(false)
            .tick_by(0.25);
        assert_eq!(ap.elapsed_ms, 50);
    }

    #[test]
    fn test_animate_presence_speed_scales_tick() {
        let ap = AnimatePresence::new()
            .duration(100)
            .present(false)
            .speed(2.0)
            .tick(25);
        assert_eq!(ap.elapsed_ms, 50);
    }
}
