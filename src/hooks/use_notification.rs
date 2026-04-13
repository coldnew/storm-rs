//! useNotification hook.

/// Notification hook for toast-style notifications.
pub struct NotificationHook {
    pub notifications: Vec<Notification>,
    pub next_id: usize,
}

#[derive(Debug, Clone)]
pub struct Notification {
    pub id: usize,
    pub message: String,
    pub level: NotificationLevel,
    pub duration_ms: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationLevel {
    Info,
    Success,
    Warning,
    Error,
}

impl NotificationHook {
    pub fn new() -> Self {
        Self {
            notifications: Vec::new(),
            next_id: 0,
        }
    }

    pub fn notify(&mut self, message: &str, level: NotificationLevel) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.notifications.push(Notification {
            id,
            message: message.to_string(),
            level,
            duration_ms: Some(5000),
        });
        id
    }

    pub fn dismiss(&mut self, id: usize) {
        self.notifications.retain(|n| n.id != id);
    }

    pub fn clear(&mut self) {
        self.notifications.clear();
    }

    pub fn tick(&mut self, delta_ms: u64) {
        for n in &mut self.notifications {
            if let Some(d) = n.duration_ms.as_mut() {
                if *d > delta_ms {
                    *d -= delta_ms;
                } else {
                    *d = 0;
                }
            }
        }
        self.notifications.retain(|n| n.duration_ms != Some(0));
    }
}

impl Default for NotificationHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_notification_add_dismiss() {
        let mut hook = NotificationHook::new();
        let id = hook.notify("Hello", NotificationLevel::Info);
        assert_eq!(hook.notifications.len(), 1);
        hook.dismiss(id);
        assert!(hook.notifications.is_empty());
    }
}
