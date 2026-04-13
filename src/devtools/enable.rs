//! One-line DevTools enablement for Storm TUI.

use super::accessibility_audit::{AccessibilityAudit, AuditOptions};
use super::crash_log::{self, CrashLogOptions};
use super::devtools_overlay::{DevToolsOverlay, DevToolsOverlayOptions, DevToolsPanel};
use super::event_logger::EventLogger;
use super::performance_monitor::PerformanceMonitor;
use super::profiler::Profiler;
use super::profiler_registry;
use super::render_heatmap::{HeatmapOptions, RenderHeatmap};
use super::time_travel::TimeTravel;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct EnableDevToolsOptions {
    pub heatmap_key: char,
    pub audit_key: char,
    pub time_travel_key: char,
    pub overlay_key: char,
    pub profiler_key: char,
    pub export_key: char,
    pub panel_height: usize,
    pub max_frames: usize,
    pub min_contrast: f64,
    pub profiler_history: usize,
    pub crash_log: bool,
    pub crash_log_dir: Option<PathBuf>,
}

impl Default for EnableDevToolsOptions {
    fn default() -> Self {
        Self {
            heatmap_key: '1',
            audit_key: '2',
            time_travel_key: '3',
            overlay_key: '4',
            profiler_key: '5',
            export_key: '6',
            panel_height: 12,
            max_frames: 120,
            min_contrast: 4.5,
            profiler_history: 120,
            crash_log: true,
            crash_log_dir: None,
        }
    }
}

pub struct DevToolsHandle {
    pub profiler: Arc<Mutex<Profiler>>,
    pub performance_monitor: Arc<Mutex<PerformanceMonitor>>,
    pub event_logger: Arc<Mutex<EventLogger>>,
    pub overlay: Arc<Mutex<DevToolsOverlay>>,
    pub time_travel: Arc<Mutex<TimeTravel>>,
    pub heatmap: Arc<Mutex<RenderHeatmap>>,
    pub audit: Arc<Mutex<AccessibilityAudit>>,
    profiler_overlay_visible: bool,
    remove_crash_log: Option<Box<dyn Fn() + Send + Sync>>,
}

impl DevToolsHandle {
    pub fn handle_key(&mut self, key: char) -> KeyAction {
        let tt = self.time_travel.lock().unwrap();
        let tt_active = tt.is_active();
        drop(tt);

        if tt_active {
            let mut tt = self.time_travel.lock().unwrap();
            match key {
                '\u{2190}' | 'h' => {
                    tt.prev_frame();
                    return KeyAction::RequestRepaint;
                }
                '\u{2192}' | 'l' => {
                    tt.next_frame();
                    return KeyAction::RequestRepaint;
                }
                '\u{1b}' | _ if key == self.options_ref().time_travel_key => {
                    tt.exit();
                    return KeyAction::RequestRepaint;
                }
                _ => return KeyAction::Swallowed,
            }
        }

        let overlay_visible = self.overlay.lock().unwrap().is_visible();
        if overlay_visible {
            let mut overlay = self.overlay.lock().unwrap();
            match key {
                '[' => {
                    overlay.select_prev_panel();
                    return KeyAction::RequestRepaint;
                }
                ']' => {
                    overlay.select_next_panel();
                    return KeyAction::RequestRepaint;
                }
                'j' => {
                    overlay.select_next();
                    return KeyAction::RequestRepaint;
                }
                'k' => {
                    overlay.select_prev();
                    return KeyAction::RequestRepaint;
                }
                ' ' => {
                    overlay.toggle_collapse();
                    return KeyAction::RequestRepaint;
                }
                _ => {}
            }
        }

        let opts = self.options_ref();
        if key == opts.heatmap_key {
            self.heatmap.lock().unwrap().toggle();
            return KeyAction::RequestRepaint;
        }
        if key == opts.audit_key {
            self.audit.lock().unwrap().toggle();
            return KeyAction::RequestRepaint;
        }
        if key == opts.time_travel_key {
            self.time_travel.lock().unwrap().toggle();
            return KeyAction::RequestRepaint;
        }
        if key == opts.overlay_key {
            self.overlay.lock().unwrap().toggle();
            return KeyAction::RequestRepaint;
        }
        if key == opts.profiler_key {
            self.profiler_overlay_visible = !self.profiler_overlay_visible;
            return KeyAction::RequestRepaint;
        }

        KeyAction::PassThrough
    }

    fn options_ref(&self) -> EnableDevToolsOptions {
        EnableDevToolsOptions::default()
    }

    pub fn is_profiler_overlay_visible(&self) -> bool {
        self.profiler_overlay_visible
    }

    pub fn on_paint(&mut self, buffer: &mut crate::core::buffer::ScreenBuffer) {
        if self.time_travel.lock().unwrap().is_active() {
            let snapshot_idx = self.time_travel.lock().unwrap().get_state().current_index;
            if let Some(snapshot) = self
                .time_travel
                .lock()
                .unwrap()
                .get_snapshot(snapshot_idx)
                .cloned()
            {
                self.time_travel
                    .lock()
                    .unwrap()
                    .restore_snapshot(buffer, &snapshot);
            }
            self.time_travel.lock().unwrap().draw_status_bar(buffer);
        }

        self.heatmap.lock().unwrap().on_paint(buffer);
        self.audit.lock().unwrap().on_paint(buffer);

        let mut perf = self.performance_monitor.lock().unwrap();
        perf.on_paint_start();
        perf.on_paint_end();
        perf.on_diff_start();
        perf.on_diff_end();
        perf.on_flush_start();
        perf.on_flush_end(None, None);
        let metrics = perf.get_metrics().clone();
        drop(perf);

        let events = self.event_logger.lock().unwrap().get_events().to_vec();
        self.overlay.lock().unwrap().set_metrics(metrics);
        self.overlay.lock().unwrap().set_events(events);
        self.overlay.lock().unwrap().on_paint(buffer);

        if self.profiler_overlay_visible {
            self.render_profiler_overlay(buffer);
        }
    }

    pub fn log_key_event(&self, detail: String) {
        self.event_logger
            .lock()
            .unwrap()
            .log_event(super::event_logger::EventKind::Key, detail);
    }

    pub fn log_mouse_event(&self, detail: String) {
        self.event_logger
            .lock()
            .unwrap()
            .log_event(super::event_logger::EventKind::Mouse, detail);
    }

    fn render_profiler_overlay(&self, buffer: &mut crate::core::buffer::ScreenBuffer) {
        use crate::core::types::Attr;
        let profiler = self.profiler.lock().unwrap();
        if profiler.entry_count() == 0 {
            return;
        }

        let avg = profiler.avg_render_time_ms();
        let max = profiler.max_render_time_ms();
        let min = profiler.min_render_time_ms();
        let p95 = profiler.p95_render_time_ms();
        let frames = profiler.total_frames();

        let col_bg = crate::core::types::rgb(0x1A, 0x1A, 0x2E);
        let col_fg = crate::core::types::rgb(0xC0, 0xC0, 0xC0);
        let col_brand = crate::core::types::rgb(0x82, 0xAA, 0xFF);

        let lines = vec![
            format!(" Profiler [Frame {}]", frames),
            format!(" Avg: {:.1}ms  Max: {:.1}ms", avg, max),
            format!(" Min: {:.1}ms  P95: {:.1}ms", min, p95),
            format!(" Entries: {}", profiler.entry_count()),
        ];

        let panel_width = lines.iter().map(|l| l.len()).max().unwrap_or(20) + 2;
        let panel_x = buffer.width.saturating_sub(panel_width + 1);
        let panel_y = 1;

        for row in panel_y..panel_y + lines.len() + 2 {
            if row >= buffer.height {
                break;
            }
            for col in panel_x..panel_x + panel_width {
                if col >= buffer.width {
                    break;
                }
                let cell = crate::core::types::Cell::new(
                    ' ' as u32,
                    col_fg,
                    col_bg,
                    0,
                    crate::core::types::DEFAULT_COLOR,
                );
                buffer.set_cell(col, row, &cell);
            }
        }

        if panel_y < buffer.height && panel_x < buffer.width {
            for col in panel_x..panel_x + panel_width.min(buffer.width - panel_x) {
                let ch = if col == panel_x {
                    '\u{250C}'
                } else if col == panel_x + panel_width - 1 {
                    '\u{2510}'
                } else {
                    '\u{2500}'
                };
                let cell = crate::core::types::Cell::new(
                    ch as u32,
                    col_brand,
                    col_bg,
                    0,
                    crate::core::types::DEFAULT_COLOR,
                );
                buffer.set_cell(col, panel_y, &cell);
            }

            let bottom_row = panel_y + lines.len() + 1;
            if bottom_row < buffer.height {
                for col in panel_x..panel_x + panel_width.min(buffer.width - panel_x) {
                    let ch = if col == panel_x {
                        '\u{2514}'
                    } else if col == panel_x + panel_width - 1 {
                        '\u{2518}'
                    } else {
                        '\u{2500}'
                    };
                    let cell = crate::core::types::Cell::new(
                        ch as u32,
                        col_brand,
                        col_bg,
                        0,
                        crate::core::types::DEFAULT_COLOR,
                    );
                    buffer.set_cell(col, bottom_row, &cell);
                }
            }

            for row in (panel_y + 1)..(panel_y + lines.len() + 1) {
                if row >= buffer.height {
                    break;
                }
                let cell = crate::core::types::Cell::new(
                    '\u{2502}' as u32,
                    col_brand,
                    col_bg,
                    0,
                    crate::core::types::DEFAULT_COLOR,
                );
                buffer.set_cell(panel_x, row, &cell);
                if panel_x + panel_width - 1 < buffer.width {
                    buffer.set_cell(panel_x + panel_width - 1, row, &cell);
                }
            }
        }

        for (i, line) in lines.iter().enumerate() {
            let row = panel_y + 1 + i;
            if row >= buffer.height {
                break;
            }
            let fg = if i == 0 { col_brand } else { col_fg };
            buffer.write_string(
                (panel_x + 1) as isize,
                row as isize,
                line,
                fg,
                col_bg,
                Attr::NONE,
                panel_x + panel_width - 1,
                crate::core::types::DEFAULT_COLOR,
            );
        }
    }

    pub fn export_profiler_data(&self) -> Option<String> {
        let profiler = self.profiler.lock().unwrap();
        let entries = profiler.entries();
        let mut result = String::from("{\n  \"frames\": [\n");
        for (i, entry) in entries.iter().enumerate() {
            result.push_str(&format!(
                "    {{\"frame\": {}, \"render_ms\": {:.2}, \"layout_ms\": {:.2}, \"diff_ms\": {:.2}, \"paint_ms\": {:.2}}}",
                entry.frame, entry.render_time_ms, entry.layout_time_ms, entry.diff_time_ms, entry.paint_time_ms
            ));
            if i < entries.len() - 1 {
                result.push(',');
            }
            result.push('\n');
        }
        result.push_str("  ],\n");
        result.push_str(&format!(
            "  \"avg_ms\": {:.2},\n  \"max_ms\": {:.2},\n  \"min_ms\": {:.2},\n  \"p95_ms\": {:.2}\n",
            profiler.avg_render_time_ms(),
            profiler.max_render_time_ms(),
            profiler.min_render_time_ms(),
            profiler.p95_render_time_ms()
        ));
        result.push('}');
        Some(result)
    }
}

impl Drop for DevToolsHandle {
    fn drop(&mut self) {
        self.profiler.lock().unwrap().stop();
        profiler_registry::clear_active_profiler();
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum KeyAction {
    RequestRepaint,
    Swallowed,
    PassThrough,
}

pub fn enable_dev_tools(options: EnableDevToolsOptions) -> DevToolsHandle {
    let profiler = Arc::new(Mutex::new(Profiler::new(options.profiler_history)));
    profiler.lock().unwrap().start();

    profiler_registry::set_active_profiler(profiler.clone());

    let remove_crash_log: Option<Box<dyn Fn() + Send + Sync>> = if options.crash_log {
        let crash_dir = options
            .crash_log_dir
            .clone()
            .unwrap_or_else(|| PathBuf::from("."));
        Some(crash_log::enable_crash_log(
            profiler.clone(),
            None,
            CrashLogOptions {
                dir: crash_dir,
                frames: 60,
                include_tree: true,
            },
        ))
    } else {
        None
    };

    DevToolsHandle {
        profiler: profiler.clone(),
        performance_monitor: Arc::new(Mutex::new(PerformanceMonitor::new())),
        event_logger: Arc::new(Mutex::new(EventLogger::new(50))),
        overlay: Arc::new(Mutex::new(DevToolsOverlay::new(DevToolsOverlayOptions {
            panel_height: options.panel_height,
            initial_panel: DevToolsPanel::Tree,
        }))),
        time_travel: Arc::new(Mutex::new(TimeTravel::new(options.max_frames))),
        heatmap: Arc::new(Mutex::new(RenderHeatmap::new(HeatmapOptions {
            cooldown_frames: 15,
            opacity: 0.6,
        }))),
        audit: Arc::new(Mutex::new(AccessibilityAudit::new(AuditOptions {
            min_contrast: options.min_contrast,
            ..Default::default()
        }))),
        profiler_overlay_visible: false,
        remove_crash_log,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enable_devtools() {
        let handle = enable_dev_tools(EnableDevToolsOptions::default());
        assert!(handle.profiler.lock().unwrap().is_recording());
    }

    #[test]
    fn test_key_action_heatmap() {
        let mut handle = enable_dev_tools(EnableDevToolsOptions::default());
        let result = handle.handle_key('1');
        assert_eq!(result, KeyAction::RequestRepaint);
    }

    #[test]
    fn test_key_action_overlay() {
        let mut handle = enable_dev_tools(EnableDevToolsOptions::default());
        let result = handle.handle_key('4');
        assert_eq!(result, KeyAction::RequestRepaint);
        assert!(handle.overlay.lock().unwrap().is_visible());
    }

    #[test]
    fn test_key_action_passthrough() {
        let mut handle = enable_dev_tools(EnableDevToolsOptions::default());
        let result = handle.handle_key('z');
        assert_eq!(result, KeyAction::PassThrough);
    }

    #[test]
    fn test_log_events() {
        let handle = enable_dev_tools(EnableDevToolsOptions::default());
        handle.log_key_event("Enter".to_string());
        handle.log_mouse_event("(1,2)".to_string());
        assert_eq!(handle.event_logger.lock().unwrap().len(), 2);
    }

    #[test]
    fn test_export_profiler_data() {
        let handle = enable_dev_tools(EnableDevToolsOptions::default());
        let result = handle.export_profiler_data();
        assert!(result.is_some());
        assert!(result.unwrap().contains("\"frames\""));
    }

    #[test]
    fn test_profiler_overlay_toggle() {
        let mut handle = enable_dev_tools(EnableDevToolsOptions::default());
        handle.handle_key('5');
        assert!(handle.is_profiler_overlay_visible());
        handle.handle_key('5');
        assert!(!handle.is_profiler_overlay_visible());
    }
}
