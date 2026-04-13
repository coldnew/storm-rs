//! Crash log — forensic dump on panics and signals.

use super::profiler::Profiler;
use super::tree_view::serialize_tree;
use crate::reconciler::types::RenderNode;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

const STORM_VERSION: &str = "0.1.0";

#[derive(Debug, Clone)]
pub struct CrashLogOptions {
    pub dir: PathBuf,
    pub frames: usize,
    pub include_tree: bool,
}

impl Default for CrashLogOptions {
    fn default() -> Self {
        Self {
            dir: PathBuf::from("."),
            frames: 60,
            include_tree: true,
        }
    }
}

#[derive(Debug, Serialize, Clone)]
pub struct CrashMemory {
    pub rss: u64,
    pub heap_used: u64,
    pub heap_total: u64,
}

#[derive(Debug, Serialize, Clone)]
pub struct CrashLogData {
    pub timestamp: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signal: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<CrashError>,
    pub last_frames: Vec<CrashFrameEntry>,
    pub memory: CrashMemory,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_tree: Option<String>,
    pub terminal_size: (usize, usize),
    pub storm_version: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct CrashError {
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stack: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Serialize, Clone)]
pub struct CrashFrameEntry {
    pub frame: u64,
    pub render_time_ms: f64,
    pub layout_time_ms: f64,
    pub diff_time_ms: f64,
    pub paint_time_ms: f64,
}

fn build_crash_data(
    profiler: &Profiler,
    tree: Option<&RenderNode>,
    frames: usize,
    include_tree: bool,
    terminal_size: (usize, usize),
    cause: Option<CrashCause>,
) -> CrashLogData {
    let entries = profiler.entries();
    let last_n_start = if entries.len() > frames {
        entries.len() - frames
    } else {
        0
    };
    let last_frames: Vec<CrashFrameEntry> = entries[last_n_start..]
        .iter()
        .map(|e| CrashFrameEntry {
            frame: e.frame,
            render_time_ms: e.render_time_ms,
            layout_time_ms: e.layout_time_ms,
            diff_time_ms: e.diff_time_ms,
            paint_time_ms: e.paint_time_ms,
        })
        .collect();

    let component_tree = if include_tree {
        tree.map(|t| serialize_tree(t, Some(50)))
    } else {
        None
    };

    let timestamp = SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| chrono_free_format(d.as_secs()))
        .unwrap_or_else(|_| "unknown".to_string());

    let mut data = CrashLogData {
        timestamp,
        last_frames,
        memory: CrashMemory {
            rss: 0,
            heap_used: 0,
            heap_total: 0,
        },
        terminal_size,
        storm_version: STORM_VERSION.to_string(),
        signal: None,
        error: None,
        component_tree,
    };

    if let Some(cause) = cause {
        if let Some(sig) = cause.signal {
            data.signal = Some(sig);
        }
        if let Some(err) = cause.error {
            data.error = Some(CrashError {
                message: err.message,
                stack: err.stack,
                name: err.name,
            });
        }
    }

    data
}

fn chrono_free_format(secs: u64) -> String {
    let days = secs / 86400;
    let remaining = secs % 86400;
    let hours = remaining / 3600;
    let mins = (remaining % 3600) / 60;
    let secs = remaining % 60;
    format!(
        "1970-01-{:02}T{:02}:{:02}:{:02}Z",
        days + 1,
        hours,
        mins,
        secs
    )
}

struct CrashCause {
    error: Option<CrashError>,
    signal: Option<String>,
}

fn write_crash_log(dir: &Path, data: &CrashLogData) -> Option<PathBuf> {
    let _ = fs::create_dir_all(dir);
    let ts = data.timestamp.replace([':', '.'], "-");
    let filename = format!("storm-crash-{}.json", ts);
    let filepath = dir.join(&filename);
    match serde_json::to_string_pretty(data) {
        Ok(json) => {
            if fs::write(&filepath, json).is_ok() {
                return Some(filepath);
            }
            None
        }
        Err(_) => None,
    }
}

struct CrashLogState {
    installed: bool,
    dir: PathBuf,
    frames: usize,
    include_tree: bool,
    terminal_size: (usize, usize),
}

pub fn enable_crash_log(
    profiler: Arc<Mutex<Profiler>>,
    tree: Option<Arc<RenderNode>>,
    options: CrashLogOptions,
) -> Box<dyn Fn() + Send + Sync> {
    let dir = options.dir;
    let frames = options.frames;
    let include_tree = options.include_tree;
    let terminal_size = (80, 24);

    let state = Arc::new(Mutex::new(CrashLogState {
        installed: true,
        dir: dir.clone(),
        frames,
        include_tree,
        terminal_size,
    }));

    let state_clone = state.clone();
    let profiler_clone = profiler.clone();
    let tree_clone = tree.clone();

    let _default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let s = state_clone.lock().unwrap();
        if !s.installed {
            return;
        }

        let error_msg = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown panic".to_string());

        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()));

        let crash_error = CrashError {
            message: error_msg,
            stack: location,
            name: Some("panic".to_string()),
        };

        let profiler = profiler_clone.lock().unwrap();
        let tree_ref = tree_clone.as_deref();
        let data = build_crash_data(
            &profiler,
            tree_ref,
            s.frames,
            s.include_tree,
            s.terminal_size,
            Some(CrashCause {
                error: Some(crash_error),
                signal: None,
            }),
        );

        if let Some(path) = write_crash_log(&s.dir, &data) {
            let _ = std::io::stderr()
                .write_all(format!("[storm] Crash log written: {}\n", path.display()).as_bytes());
        }
    }));

    let state_cleanup = state.clone();
    Box::new(move || {
        let mut s = state_cleanup.lock().unwrap();
        s.installed = false;
    })
}

pub fn write_manual_crash_log(
    dir: &Path,
    profiler: &Profiler,
    tree: Option<&RenderNode>,
    terminal_size: (usize, usize),
    frames: usize,
    include_tree: bool,
    error_message: &str,
) -> Option<PathBuf> {
    let crash_error = CrashError {
        message: error_message.to_string(),
        stack: None,
        name: None,
    };
    let data = build_crash_data(
        profiler,
        tree,
        frames,
        include_tree,
        terminal_size,
        Some(CrashCause {
            error: Some(crash_error),
            signal: None,
        }),
    );
    write_crash_log(dir, &data)
}

use std::io::Write;

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_crash_log_data_serialization() {
        let data = CrashLogData {
            timestamp: "2024-01-01T00:00:00Z".to_string(),
            signal: None,
            error: Some(CrashError {
                message: "test error".to_string(),
                stack: None,
                name: None,
            }),
            last_frames: vec![],
            memory: CrashMemory {
                rss: 0,
                heap_used: 0,
                heap_total: 0,
            },
            component_tree: None,
            terminal_size: (80, 24),
            storm_version: "0.1.0".to_string(),
        };
        let json = serde_json::to_string(&data).unwrap();
        assert!(json.contains("test error"));
    }

    #[test]
    fn test_write_crash_log() {
        let dir = std::env::temp_dir().join("storm_crash_test");
        let _ = fs::create_dir_all(&dir);

        let data = CrashLogData {
            timestamp: "2024-01-01T00-00-00Z".to_string(),
            signal: None,
            error: None,
            last_frames: vec![],
            memory: CrashMemory {
                rss: 0,
                heap_used: 0,
                heap_total: 0,
            },
            component_tree: None,
            terminal_size: (80, 24),
            storm_version: "0.1.0".to_string(),
        };

        let result = write_crash_log(&dir, &data);
        assert!(result.is_some());
        let path = result.unwrap();
        assert!(path.exists());
        let _ = fs::remove_file(&path);
        let _ = fs::remove_dir(&dir);
    }

    #[test]
    fn test_build_crash_data() {
        let profiler = Profiler::new(100);
        let data = build_crash_data(&profiler, None, 60, false, (80, 24), None);
        assert_eq!(data.storm_version, "0.1.0");
        assert_eq!(data.terminal_size, (80, 24));
    }

    #[test]
    fn test_chrono_free_format() {
        let result = chrono_free_format(0);
        assert_eq!(result, "1970-01-01T00:00:00Z");
    }
}
