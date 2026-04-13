//! Transition component.

use crate::components::animate_presence::{AnimatePresence, PresenceMode, PresenceState};
use crate::core::easing::Easing;

/// Transition stage computed from progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionStage {
    Enter,
    EnterActive,
    Entered,
    Exit,
    ExitActive,
    Exited,
}

/// Transition wrapper to represent a state phase.
pub struct Transition {
    pub content: String,
    pub phase: String,
    pub duration_ms: u64,
    pub elapsed_ms: u64,
    pub easing: Easing,
    pub from_opacity: f32,
    pub to_opacity: f32,
    pub from_offset_y: i32,
    pub to_offset_y: i32,
    pub repeat_count: Option<u32>,
    pub cycle_index: u32,
    pub yoyo: bool,
    pub speed: f32,
}

impl Transition {
    pub fn new(content: &str) -> Self {
        Self {
            content: content.to_string(),
            phase: "enter".to_string(),
            duration_ms: 300,
            elapsed_ms: 0,
            easing: Easing::EaseInOutQuad,
            from_opacity: 0.0,
            to_opacity: 1.0,
            from_offset_y: 1,
            to_offset_y: 0,
            repeat_count: Some(0),
            cycle_index: 0,
            yoyo: false,
            speed: 1.0,
        }
    }

    pub fn phase(mut self, phase: &str) -> Self {
        self.phase = phase.to_string();
        self
    }

    pub fn duration(mut self, duration_ms: u64) -> Self {
        self.duration_ms = duration_ms.max(1);
        self
    }

    pub fn elapsed(mut self, elapsed_ms: u64) -> Self {
        self.elapsed_ms = elapsed_ms;
        self
    }

    pub fn easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }

    pub fn opacity(mut self, from: f32, to: f32) -> Self {
        self.from_opacity = from.clamp(0.0, 1.0);
        self.to_opacity = to.clamp(0.0, 1.0);
        self
    }

    pub fn offset_y(mut self, from: i32, to: i32) -> Self {
        self.from_offset_y = from;
        self.to_offset_y = to;
        self
    }

    pub fn tick(mut self, delta_ms: u64) -> Self {
        let scaled = ((delta_ms as f32) * self.speed).round().max(0.0) as u64;
        let mut remaining = scaled;
        while remaining > 0 {
            let left_in_cycle = self.duration_ms.saturating_sub(self.elapsed_ms);
            if remaining < left_in_cycle {
                self.elapsed_ms += remaining;
                break;
            }

            self.elapsed_ms = self.duration_ms;
            remaining -= left_in_cycle;

            if self.can_advance_cycle() {
                self.cycle_index = self.cycle_index.saturating_add(1);
                self.elapsed_ms = 0;
            } else {
                break;
            }
        }
        self
    }

    pub fn tick_by(mut self, delta: f32) -> Self {
        let scaled = ((self.duration_ms as f32) * delta.max(0.0)).round() as u64;
        self = self.tick(scaled);
        self
    }

    pub fn reset(mut self) -> Self {
        self.elapsed_ms = 0;
        self.cycle_index = 0;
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
        let linear = (self.elapsed_ms as f64 / self.duration_ms.max(1) as f64).clamp(0.0, 1.0);
        let mut eased = (self.easing.to_fn())(linear).clamp(0.0, 1.0) as f32;
        if self.yoyo && self.cycle_index % 2 == 1 {
            eased = 1.0 - eased;
        }
        eased
    }

    pub fn stage(&self) -> TransitionStage {
        let p = self.progress();
        if self.phase.starts_with("exit") {
            if p <= 0.0 {
                TransitionStage::Exit
            } else if p >= 1.0 {
                TransitionStage::Exited
            } else {
                TransitionStage::ExitActive
            }
        } else if p <= 0.0 {
            TransitionStage::Enter
        } else if p >= 1.0 {
            TransitionStage::Entered
        } else {
            TransitionStage::EnterActive
        }
    }

    pub fn current_opacity(&self) -> f32 {
        let p = self.progress();
        self.from_opacity + (self.to_opacity - self.from_opacity) * p
    }

    pub fn current_offset_y(&self) -> i32 {
        let p = self.progress();
        let value = self.from_offset_y as f32 + (self.to_offset_y - self.from_offset_y) as f32 * p;
        value.round() as i32
    }

    pub fn render(&self) -> String {
        format!(
            "[{} {:.0}% op={:.2} y={}] {}",
            self.phase,
            self.progress() * 100.0,
            self.current_opacity(),
            self.current_offset_y(),
            self.content
        )
    }
}

/// Choreography helper combining AnimatePresence + Transition pair.
pub struct PresenceTransition {
    pub content: String,
    pub presence: AnimatePresence,
    pub enter: Transition,
    pub exit: Transition,
}

impl PresenceTransition {
    pub fn new(content: &str) -> Self {
        Self {
            content: content.to_string(),
            presence: AnimatePresence::new().labels("enter", "exit"),
            enter: Transition::new(content)
                .phase("enter")
                .opacity(0.0, 1.0)
                .offset_y(1, 0),
            exit: Transition::new(content)
                .phase("exit")
                .opacity(1.0, 0.0)
                .offset_y(0, 1),
        }
    }

    pub fn mode(mut self, mode: PresenceMode) -> Self {
        self.presence = self.presence.mode(mode);
        self
    }

    pub fn duration(mut self, duration_ms: u64) -> Self {
        self.presence = self.presence.duration(duration_ms);
        self.enter = self.enter.duration(duration_ms);
        self.exit = self.exit.duration(duration_ms);
        self
    }

    pub fn easing(mut self, easing: Easing) -> Self {
        self.presence = self.presence.easing(easing);
        self.enter = self.enter.easing(easing);
        self.exit = self.exit.easing(easing);
        self
    }

    pub fn repeat(mut self, repeat_count: u32) -> Self {
        self.presence = self.presence.repeat(repeat_count);
        self.enter = self.enter.repeat(repeat_count);
        self.exit = self.exit.repeat(repeat_count);
        self
    }

    pub fn repeat_infinite(mut self, enabled: bool) -> Self {
        self.presence = self.presence.repeat_infinite(enabled);
        self.enter = self.enter.repeat_infinite(enabled);
        self.exit = self.exit.repeat_infinite(enabled);
        self
    }

    pub fn yoyo(mut self, yoyo: bool) -> Self {
        self.presence = self.presence.yoyo(yoyo);
        self.enter = self.enter.yoyo(yoyo);
        self.exit = self.exit.yoyo(yoyo);
        self
    }

    pub fn speed(mut self, speed: f32) -> Self {
        self.presence = self.presence.speed(speed);
        self.enter = self.enter.speed(speed);
        self.exit = self.exit.speed(speed);
        self
    }

    pub fn loop_presence(mut self, enabled: bool) -> Self {
        self.presence = self.presence.loop_presence(enabled);
        self
    }

    pub fn present(mut self, present: bool) -> Self {
        let prev_state = self.presence.state;
        self.presence = self.presence.present(present);
        let next_state = self.presence.state;
        if next_state != prev_state {
            match next_state {
                PresenceState::Entering => {
                    self.enter = self.enter.reset().phase("enter");
                }
                PresenceState::Exiting => {
                    self.exit = self.exit.reset().phase("exit");
                }
                _ => {}
            }
        }
        self
    }

    pub fn tick(mut self, delta_ms: u64) -> Self {
        let prev_state = self.presence.state;

        match prev_state {
            PresenceState::Entering => {
                self.enter = self.enter.tick(delta_ms);
            }
            PresenceState::Exiting => {
                self.exit = self.exit.tick(delta_ms);
            }
            _ => {}
        }

        self.presence = self.presence.tick(delta_ms);

        if prev_state != self.presence.state {
            match self.presence.state {
                PresenceState::Entering => {
                    self.enter = self.enter.reset().phase("enter");
                }
                PresenceState::Exiting => {
                    self.exit = self.exit.reset().phase("exit");
                }
                _ => {}
            }
        }

        self
    }

    pub fn active_transition(&self) -> &Transition {
        match self.presence.state {
            PresenceState::Entering | PresenceState::Present => &self.enter,
            PresenceState::Exiting | PresenceState::Absent => &self.exit,
        }
    }

    pub fn render(&self) -> String {
        format!(
            "{} {}",
            self.presence.render(),
            self.active_transition().render()
        )
    }
}

impl crate::reconciler::paint::Paint for Transition {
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

impl crate::reconciler::paint::Paint for PresenceTransition {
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
    fn test_transition_progress() {
        let t = Transition::new("x").duration(1000).elapsed(500);
        assert!(t.progress() > 0.0);
        assert!(t.progress() < 1.0);
    }

    #[test]
    fn test_transition_stage_entered() {
        let t = Transition::new("x").duration(100).elapsed(100);
        assert_eq!(t.stage(), TransitionStage::Entered);
    }

    #[test]
    fn test_transition_stage_exited() {
        let t = Transition::new("x")
            .phase("exit")
            .duration(100)
            .elapsed(100);
        assert_eq!(t.stage(), TransitionStage::Exited);
    }

    #[test]
    fn test_transition_interpolates_visuals() {
        let t = Transition::new("x")
            .duration(100)
            .elapsed(50)
            .opacity(0.2, 0.8)
            .offset_y(4, 0);
        assert!(t.current_opacity() > 0.2 && t.current_opacity() < 0.8);
        assert!(t.current_offset_y() < 4 && t.current_offset_y() > 0);
    }

    #[test]
    fn test_transition_repeat_and_yoyo_cycles() {
        let t = Transition::new("x")
            .duration(100)
            .repeat(2)
            .yoyo(true)
            .tick(100)
            .tick(50);
        assert_eq!(t.cycle_index, 1);
        assert!(t.progress() < 0.6);
    }

    #[test]
    fn test_transition_repeat_stops_after_limit() {
        let t = Transition::new("x").duration(100).repeat(1).tick(250);
        assert_eq!(t.cycle_index, 1);
        assert_eq!(t.elapsed_ms, 100);
    }

    #[test]
    fn test_transition_tick_by_scales_duration() {
        let t = Transition::new("x").duration(200).tick_by(0.5);
        assert_eq!(t.elapsed_ms, 100);
    }

    #[test]
    fn test_presence_transition_wait_choreography() {
        let p = PresenceTransition::new("panel")
            .mode(PresenceMode::Wait)
            .duration(100)
            .present(false)
            .present(true);

        assert_eq!(p.presence.state, PresenceState::Exiting);

        let p = p.tick(100);
        assert_eq!(p.presence.state, PresenceState::Entering);
        assert_eq!(p.enter.elapsed_ms, 0);
    }

    #[test]
    fn test_presence_transition_sync_enter_exit() {
        let p = PresenceTransition::new("panel")
            .duration(100)
            .present(false)
            .tick(100);
        assert_eq!(p.presence.state, PresenceState::Absent);

        let p = p.present(true).tick(50);
        assert_eq!(p.presence.state, PresenceState::Entering);
        assert!(p.active_transition().current_opacity() > 0.0);
    }

    #[test]
    fn test_presence_transition_repeat_yoyo_passthrough() {
        let p = PresenceTransition::new("panel")
            .duration(100)
            .repeat(1)
            .yoyo(true)
            .present(false)
            .tick(100)
            .tick(25);
        assert!(p.presence.cycle_index <= 1);
    }

    #[test]
    fn test_presence_transition_speed_passthrough() {
        let p = PresenceTransition::new("panel")
            .duration(100)
            .speed(2.0)
            .present(false)
            .tick(25);
        assert!(p.exit.elapsed_ms >= 50);
    }
}
