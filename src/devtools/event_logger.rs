//! Event logger — ring buffer of recent input events for DevTools inspection.

use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq)]
pub enum EventKind {
    Key,
    Mouse,
    Paste,
    Resize,
}

#[derive(Debug, Clone)]
pub struct LoggedEvent {
    pub kind: EventKind,
    pub detail: String,
    pub timestamp: u64,
}

pub struct EventLogger {
    buffer: Vec<LoggedEvent>,
    capacity: usize,
}

impl EventLogger {
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: Vec::with_capacity(capacity),
            capacity,
        }
    }

    pub fn log(&mut self, event: LoggedEvent) {
        self.buffer.insert(0, event);
        self.buffer.truncate(self.capacity);
    }

    pub fn log_event(&mut self, kind: EventKind, detail: String) {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        self.log(LoggedEvent {
            kind,
            detail,
            timestamp: ts,
        });
    }

    pub fn get_events(&self) -> &[LoggedEvent] {
        &self.buffer
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
    }

    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_logger_creation() {
        let logger = EventLogger::new(20);
        assert!(logger.is_empty());
        assert_eq!(logger.len(), 0);
    }

    #[test]
    fn test_event_logger_log() {
        let mut logger = EventLogger::new(20);
        logger.log_event(EventKind::Key, "Enter".to_string());
        assert_eq!(logger.len(), 1);
        assert_eq!(logger.get_events()[0].detail, "Enter");
    }

    #[test]
    fn test_event_logger_ring_buffer() {
        let mut logger = EventLogger::new(3);
        for i in 0..5 {
            logger.log_event(EventKind::Key, format!("key_{i}"));
        }
        assert_eq!(logger.len(), 3);
        assert_eq!(logger.get_events()[0].detail, "key_4");
        assert_eq!(logger.get_events()[2].detail, "key_2");
    }

    #[test]
    fn test_event_logger_clear() {
        let mut logger = EventLogger::new(20);
        logger.log_event(EventKind::Mouse, "click".to_string());
        logger.clear();
        assert!(logger.is_empty());
    }

    #[test]
    fn test_event_logger_event_types() {
        let mut logger = EventLogger::new(20);
        logger.log_event(EventKind::Key, "a".to_string());
        logger.log_event(EventKind::Mouse, "(1,2)".to_string());
        logger.log_event(EventKind::Paste, "text".to_string());
        logger.log_event(EventKind::Resize, "80x24".to_string());

        let events = logger.get_events();
        assert!(matches!(events[3].kind, EventKind::Key));
        assert!(matches!(events[2].kind, EventKind::Mouse));
        assert!(matches!(events[1].kind, EventKind::Paste));
        assert!(matches!(events[0].kind, EventKind::Resize));
    }
}
