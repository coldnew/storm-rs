//! Performance profiler for tracking render times.

use std::time::Instant;

/// Profile entry for a single render frame.
#[derive(Debug, Clone)]
pub struct ProfileEntry {
    pub frame: u64,
    pub render_time_ms: f64,
    pub layout_time_ms: f64,
    pub diff_time_ms: f64,
    pub paint_time_ms: f64,
    pub timestamp: Instant,
}

/// Profiler for tracking performance metrics.
pub struct Profiler {
    entries: Vec<ProfileEntry>,
    max_entries: usize,
    is_recording: bool,
    total_frames: u64,
}

impl Profiler {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: Vec::with_capacity(max_entries),
            max_entries,
            is_recording: false,
            total_frames: 0,
        }
    }

    pub fn start(&mut self) {
        self.is_recording = true;
    }

    pub fn stop(&mut self) {
        self.is_recording = false;
    }

    pub fn record(&mut self, entry: ProfileEntry) {
        if !self.is_recording {
            return;
        }
        self.total_frames += 1;
        if self.entries.len() >= self.max_entries {
            self.entries.remove(0);
        }
        self.entries.push(entry);
    }

    pub fn avg_render_time_ms(&self) -> f64 {
        if self.entries.is_empty() {
            return 0.0;
        }
        self.entries.iter().map(|e| e.render_time_ms).sum::<f64>() / self.entries.len() as f64
    }

    pub fn max_render_time_ms(&self) -> f64 {
        self.entries
            .iter()
            .map(|e| e.render_time_ms)
            .fold(0.0, f64::max)
    }

    pub fn min_render_time_ms(&self) -> f64 {
        self.entries
            .iter()
            .map(|e| e.render_time_ms)
            .fold(f64::MAX, f64::min)
    }

    pub fn p95_render_time_ms(&self) -> f64 {
        if self.entries.is_empty() {
            return 0.0;
        }
        let mut times: Vec<f64> = self.entries.iter().map(|e| e.render_time_ms).collect();
        times.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let idx = (times.len() as f64 * 0.95).floor() as usize;
        times[idx.min(times.len() - 1)]
    }

    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    pub fn total_frames(&self) -> u64 {
        self.total_frames
    }

    pub fn is_recording(&self) -> bool {
        self.is_recording
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.total_frames = 0;
    }

    pub fn entries(&self) -> &[ProfileEntry] {
        &self.entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_profiler_creation() {
        let profiler = Profiler::new(100);
        assert!(!profiler.is_recording());
        assert_eq!(profiler.entry_count(), 0);
    }

    #[test]
    fn test_profiler_recording() {
        let mut profiler = Profiler::new(100);
        profiler.start();
        assert!(profiler.is_recording());

        profiler.record(ProfileEntry {
            frame: 1,
            render_time_ms: 5.0,
            layout_time_ms: 1.0,
            diff_time_ms: 2.0,
            paint_time_ms: 2.0,
            timestamp: Instant::now(),
        });
        assert_eq!(profiler.entry_count(), 1);
        assert!((profiler.avg_render_time_ms() - 5.0).abs() < 0.001);
    }

    #[test]
    fn test_profiler_not_recording() {
        let mut profiler = Profiler::new(100);
        profiler.record(ProfileEntry {
            frame: 1,
            render_time_ms: 5.0,
            layout_time_ms: 1.0,
            diff_time_ms: 2.0,
            paint_time_ms: 2.0,
            timestamp: Instant::now(),
        });
        assert_eq!(profiler.entry_count(), 0);
    }

    #[test]
    fn test_profiler_max_entries() {
        let mut profiler = Profiler::new(3);
        profiler.start();
        for i in 0..5 {
            profiler.record(ProfileEntry {
                frame: i,
                render_time_ms: i as f64,
                layout_time_ms: 0.0,
                diff_time_ms: 0.0,
                paint_time_ms: 0.0,
                timestamp: Instant::now(),
            });
        }
        assert_eq!(profiler.entry_count(), 3);
    }

    #[test]
    fn test_profiler_stats() {
        let mut profiler = Profiler::new(100);
        profiler.start();
        for i in 0..10 {
            profiler.record(ProfileEntry {
                frame: i,
                render_time_ms: (i + 1) as f64,
                layout_time_ms: 0.0,
                diff_time_ms: 0.0,
                paint_time_ms: 0.0,
                timestamp: Instant::now(),
            });
        }
        assert!((profiler.avg_render_time_ms() - 5.5).abs() < 0.001);
        assert!((profiler.max_render_time_ms() - 10.0).abs() < 0.001);
        assert!((profiler.min_render_time_ms() - 1.0).abs() < 0.001);
    }
}
