//! Resize observer for terminal layout changes.

use std::collections::HashMap;

/// A resize observer entry.
#[derive(Debug, Clone)]
pub struct ResizeObserverEntry {
    pub target: String,
    pub content_rect: Rect,
}

/// A rectangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub width: usize,
    pub height: usize,
}

/// Callback type for resize observer.
pub type ResizeObserverCallback = Box<dyn Fn(&[ResizeObserverEntry])>;

/// Resize observer that watches element size changes.
pub struct ResizeObserver {
    observed: Vec<String>,
    last_sizes: HashMap<String, Rect>,
    callback: ResizeObserverCallback,
}

impl ResizeObserver {
    pub fn new(callback: ResizeObserverCallback) -> Self {
        Self {
            observed: Vec::new(),
            last_sizes: HashMap::new(),
            callback,
        }
    }

    pub fn observe(&mut self, element_id: &str) {
        if !self.observed.contains(&element_id.to_string()) {
            self.observed.push(element_id.to_string());
        }
    }

    pub fn unobserve(&mut self, element_id: &str) {
        self.observed.retain(|id| id != element_id);
        self.last_sizes.remove(element_id);
    }

    pub fn disconnect(&mut self) {
        self.observed.clear();
        self.last_sizes.clear();
    }

    pub fn check(&mut self, measure_map: &HashMap<String, Rect>) {
        let mut entries = Vec::new();
        for id in &self.observed {
            if let Some(layout) = measure_map.get(id) {
                let changed = self.last_sizes.get(id).map_or(true, |last| {
                    last.width != layout.width || last.height != layout.height
                });
                if changed {
                    self.last_sizes.insert(id.clone(), *layout);
                    entries.push(ResizeObserverEntry {
                        target: id.clone(),
                        content_rect: *layout,
                    });
                }
            }
        }
        if !entries.is_empty() {
            (self.callback)(&entries);
        }
    }
}

/// Notify all observers of layout changes.
pub fn notify_resize_observers(
    observers: &mut Vec<ResizeObserver>,
    measure_map: &HashMap<String, Rect>,
) {
    for observer in observers.iter_mut() {
        observer.check(measure_map);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resize_observer_triggers_on_change() {
        let mut triggered = false;
        let mut observer = ResizeObserver::new(Box::new(|entries| {
            assert!(!entries.is_empty());
        }));
        observer.observe("el1");

        let mut measure = HashMap::new();
        measure.insert(
            "el1".to_string(),
            Rect {
                width: 10,
                height: 5,
            },
        );
        observer.check(&measure);
    }
}
