//! Performance monitor — tracks render pipeline timing metrics.

use std::time::Instant;

#[derive(Debug, Clone)]
pub struct PerformanceMetrics {
    pub frame_count: u64,
    pub last_paint_ms: f64,
    pub last_diff_ms: f64,
    pub last_flush_ms: f64,
    pub avg_fps: u32,
    pub cells_changed: usize,
    pub total_cells: usize,
}

impl Default for PerformanceMetrics {
    fn default() -> Self {
        Self {
            frame_count: 0,
            last_paint_ms: 0.0,
            last_diff_ms: 0.0,
            last_flush_ms: 0.0,
            avg_fps: 0,
            cells_changed: 0,
            total_cells: 0,
        }
    }
}

pub struct PerformanceMonitor {
    metrics: PerformanceMetrics,
    paint_start: Option<Instant>,
    diff_start: Option<Instant>,
    flush_start: Option<Instant>,
    fps_window_start: Instant,
    fps_frame_count: u32,
}

impl PerformanceMonitor {
    pub fn new() -> Self {
        Self {
            metrics: PerformanceMetrics::default(),
            paint_start: None,
            diff_start: None,
            flush_start: None,
            fps_window_start: Instant::now(),
            fps_frame_count: 0,
        }
    }

    pub fn on_paint_start(&mut self) {
        self.paint_start = Some(Instant::now());
    }

    pub fn on_paint_end(&mut self) {
        if let Some(start) = self.paint_start.take() {
            self.metrics.last_paint_ms = start.elapsed().as_secs_f64() * 1000.0;
        }
    }

    pub fn on_diff_start(&mut self) {
        self.diff_start = Some(Instant::now());
    }

    pub fn on_diff_end(&mut self) {
        if let Some(start) = self.diff_start.take() {
            self.metrics.last_diff_ms = start.elapsed().as_secs_f64() * 1000.0;
        }
    }

    pub fn on_flush_start(&mut self) {
        self.flush_start = Some(Instant::now());
    }

    pub fn on_flush_end(&mut self, cells_changed: Option<usize>, total_cells: Option<usize>) {
        if let Some(start) = self.flush_start.take() {
            self.metrics.last_flush_ms = start.elapsed().as_secs_f64() * 1000.0;
        }
        self.metrics.frame_count += 1;
        if let Some(c) = cells_changed {
            self.metrics.cells_changed = c;
        }
        if let Some(t) = total_cells {
            self.metrics.total_cells = t;
        }
        self.tick_fps();
    }

    fn tick_fps(&mut self) {
        self.fps_frame_count += 1;
        let elapsed = self.fps_window_start.elapsed().as_secs_f64();
        if elapsed >= 1.0 {
            self.metrics.avg_fps = (self.fps_frame_count as f64 / elapsed).round() as u32;
            self.fps_frame_count = 0;
            self.fps_window_start = Instant::now();
        }
    }

    pub fn get_metrics(&self) -> &PerformanceMetrics {
        &self.metrics
    }

    pub fn reset(&mut self) {
        self.metrics = PerformanceMetrics::default();
        self.fps_window_start = Instant::now();
        self.fps_frame_count = 0;
    }
}

impl Default for PerformanceMonitor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_performance_monitor_creation() {
        let monitor = PerformanceMonitor::new();
        let m = monitor.get_metrics();
        assert_eq!(m.frame_count, 0);
        assert_eq!(m.last_paint_ms, 0.0);
    }

    #[test]
    fn test_performance_monitor_paint_timing() {
        let mut monitor = PerformanceMonitor::new();
        monitor.on_paint_start();
        thread::sleep(Duration::from_millis(1));
        monitor.on_paint_end();
        assert!(monitor.get_metrics().last_paint_ms > 0.0);
    }

    #[test]
    fn test_performance_monitor_frame_count() {
        let mut monitor = PerformanceMonitor::new();
        monitor.on_flush_start();
        monitor.on_flush_end(None, None);
        monitor.on_flush_start();
        monitor.on_flush_end(None, None);
        assert_eq!(monitor.get_metrics().frame_count, 2);
    }

    #[test]
    fn test_performance_monitor_cells_changed() {
        let mut monitor = PerformanceMonitor::new();
        monitor.on_flush_start();
        monitor.on_flush_end(Some(42), Some(1920));
        let m = monitor.get_metrics();
        assert_eq!(m.cells_changed, 42);
        assert_eq!(m.total_cells, 1920);
    }

    #[test]
    fn test_performance_monitor_reset() {
        let mut monitor = PerformanceMonitor::new();
        monitor.on_flush_start();
        monitor.on_flush_end(Some(10), Some(100));
        monitor.reset();
        assert_eq!(monitor.get_metrics().frame_count, 0);
    }
}
