//! Frame scheduler for controlling render timing.

use std::time::{Duration, Instant};

/// Scheduler state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchedulerState {
    Idle,
    Running,
    Paused,
    Stopped,
}

/// Frame scheduler that controls render timing.
pub struct FrameScheduler {
    target_fps: u32,
    frame_interval: Duration,
    state: SchedulerState,
    frame_count: u64,
    last_frame_time: Option<Instant>,
    total_render_time_ms: f64,
}

impl FrameScheduler {
    pub fn new(target_fps: u32) -> Self {
        let frame_interval = if target_fps > 0 {
            Duration::from_millis(1000 / target_fps as u64)
        } else {
            Duration::from_millis(16) // ~60fps default
        };

        Self {
            target_fps,
            frame_interval,
            state: SchedulerState::Idle,
            frame_count: 0,
            last_frame_time: None,
            total_render_time_ms: 0.0,
        }
    }

    /// Start the scheduler.
    pub fn start(&mut self) {
        self.state = SchedulerState::Running;
        self.last_frame_time = Some(Instant::now());
    }

    /// Pause the scheduler.
    pub fn pause(&mut self) {
        self.state = SchedulerState::Paused;
    }

    /// Resume the scheduler.
    pub fn resume(&mut self) {
        if self.state == SchedulerState::Paused {
            self.state = SchedulerState::Running;
            self.last_frame_time = Some(Instant::now());
        }
    }

    /// Stop the scheduler.
    pub fn stop(&mut self) {
        self.state = SchedulerState::Stopped;
    }

    /// Check if it's time for the next frame.
    pub fn should_render(&self) -> bool {
        if self.state != SchedulerState::Running {
            return false;
        }

        if let Some(last) = self.last_frame_time {
            last.elapsed() >= self.frame_interval
        } else {
            true
        }
    }

    /// Mark a frame as rendered.
    pub fn mark_frame(&mut self, render_time_ms: f64) {
        self.frame_count += 1;
        self.last_frame_time = Some(Instant::now());
        self.total_render_time_ms += render_time_ms;
    }

    /// Get the current frame count.
    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    /// Get the current state.
    pub fn state(&self) -> SchedulerState {
        self.state
    }

    /// Get the average render time.
    pub fn avg_render_time_ms(&self) -> f64 {
        if self.frame_count > 0 {
            self.total_render_time_ms / self.frame_count as f64
        } else {
            0.0
        }
    }

    /// Get the target FPS.
    pub fn target_fps(&self) -> u32 {
        self.target_fps
    }

    /// Set the target FPS.
    pub fn set_target_fps(&mut self, fps: u32) {
        self.target_fps = fps;
        self.frame_interval = if fps > 0 {
            Duration::from_millis(1000 / fps as u64)
        } else {
            Duration::from_millis(16)
        };
    }

    /// Get time until next frame.
    pub fn time_until_next_frame(&self) -> Duration {
        if let Some(last) = self.last_frame_time {
            let elapsed = last.elapsed();
            if elapsed >= self.frame_interval {
                Duration::ZERO
            } else {
                self.frame_interval - elapsed
            }
        } else {
            Duration::ZERO
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scheduler_creation() {
        let scheduler = FrameScheduler::new(60);
        assert_eq!(scheduler.target_fps(), 60);
        assert_eq!(scheduler.frame_count(), 0);
        assert_eq!(scheduler.state(), SchedulerState::Idle);
    }

    #[test]
    fn test_scheduler_start_stop() {
        let mut scheduler = FrameScheduler::new(60);
        scheduler.start();
        assert_eq!(scheduler.state(), SchedulerState::Running);

        scheduler.stop();
        assert_eq!(scheduler.state(), SchedulerState::Stopped);
    }

    #[test]
    fn test_scheduler_pause_resume() {
        let mut scheduler = FrameScheduler::new(60);
        scheduler.start();
        assert_eq!(scheduler.state(), SchedulerState::Running);

        scheduler.pause();
        assert_eq!(scheduler.state(), SchedulerState::Paused);

        scheduler.resume();
        assert_eq!(scheduler.state(), SchedulerState::Running);
    }

    #[test]
    fn test_mark_frame() {
        let mut scheduler = FrameScheduler::new(60);
        scheduler.start();
        scheduler.mark_frame(5.0);
        assert_eq!(scheduler.frame_count(), 1);
        assert_eq!(scheduler.avg_render_time_ms(), 5.0);

        scheduler.mark_frame(3.0);
        assert_eq!(scheduler.frame_count(), 2);
        assert!((scheduler.avg_render_time_ms() - 4.0).abs() < 0.001);
    }

    #[test]
    fn test_set_target_fps() {
        let mut scheduler = FrameScheduler::new(30);
        assert_eq!(scheduler.target_fps(), 30);

        scheduler.set_target_fps(120);
        assert_eq!(scheduler.target_fps(), 120);
    }
}
