//! Profiler registry — module-level singleton for the active profiler.

use super::profiler::Profiler;
use std::sync::{Arc, Mutex, OnceLock};

static ACTIVE_PROFILER: OnceLock<Arc<Mutex<Option<Arc<Mutex<Profiler>>>>>> = OnceLock::new();

fn get_registry() -> &'static Arc<Mutex<Option<Arc<Mutex<Profiler>>>>> {
    ACTIVE_PROFILER.get_or_init(|| Arc::new(Mutex::new(None)))
}

pub fn set_active_profiler(profiler: Arc<Mutex<Profiler>>) {
    let mut guard = get_registry().lock().unwrap();
    *guard = Some(profiler);
}

pub fn with_active_profiler<F, R>(f: F) -> Option<R>
where
    F: Fn(&mut Profiler) -> R,
{
    let guard = get_registry().lock().unwrap();
    match guard.as_ref() {
        Some(profiler_arc) => {
            let mut profiler = profiler_arc.lock().unwrap();
            Some(f(&mut profiler))
        }
        None => None,
    }
}

pub fn has_active_profiler() -> bool {
    let guard = get_registry().lock().unwrap();
    guard.is_some()
}

pub fn clear_active_profiler() {
    let mut guard = get_registry().lock().unwrap();
    *guard = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_profiler_registry_none() {
        assert!(!has_active_profiler());
        assert!(with_active_profiler(|_| 42).is_none());
    }

    #[test]
    fn test_profiler_registry_clear() {
        clear_active_profiler();
        assert!(!has_active_profiler());
    }
}
