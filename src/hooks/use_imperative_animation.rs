//! useImperativeAnimation hook.

/// Imperative animation hook for programmatic animation control.
pub struct ImperativeAnimationHook {
    pub progress: f32,
    pub duration_ms: u64,
    pub elapsed_ms: u64,
    pub is_running: bool,
    pub easing_fn: fn(f32) -> f32,
}

impl ImperativeAnimationHook {
    pub fn new(duration_ms: u64) -> Self {
        Self {
            progress: 0.0,
            duration_ms,
            elapsed_ms: 0,
            is_running: false,
            easing_fn: |t| t,
        }
    }

    pub fn with_easing(mut self, f: fn(f32) -> f32) -> Self {
        self.easing_fn = f;
        self
    }

    pub fn play(&mut self) {
        self.is_running = true;
        self.elapsed_ms = 0;
        self.progress = 0.0;
    }

    pub fn pause(&mut self) {
        self.is_running = false;
    }

    pub fn resume(&mut self) {
        self.is_running = true;
    }

    pub fn reset(&mut self) {
        self.is_running = false;
        self.elapsed_ms = 0;
        self.progress = 0.0;
    }

    pub fn seek(&mut self, progress: f32) {
        self.progress = progress.clamp(0.0, 1.0);
        self.elapsed_ms = (self.progress * self.duration_ms as f32) as u64;
    }

    pub fn tick(&mut self, delta_ms: u64) {
        if !self.is_running {
            return;
        }
        self.elapsed_ms = (self.elapsed_ms + delta_ms).min(self.duration_ms);
        let raw = self.elapsed_ms as f32 / self.duration_ms as f32;
        self.progress = (self.easing_fn)(raw);
        if self.elapsed_ms >= self.duration_ms {
            self.is_running = false;
            self.progress = 1.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_imperative_animation_play_tick() {
        let mut hook = ImperativeAnimationHook::new(100);
        hook.play();
        hook.tick(50);
        assert!(hook.progress > 0.4 && hook.progress < 0.6);
    }

    #[test]
    fn test_imperative_animation_seek() {
        let mut hook = ImperativeAnimationHook::new(100);
        hook.seek(0.5);
        assert!((hook.progress - 0.5).abs() < 0.01);
    }
}
