//! useAnnounce hook.

/// Announce hook for screen reader messages.
pub struct AnnounceHook {
    pub messages: Vec<String>,
    pub politeness: Politeness,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Politeness {
    Polite,
    Assertive,
}

impl AnnounceHook {
    pub fn new() -> Self {
        Self {
            messages: Vec::new(),
            politeness: Politeness::Polite,
        }
    }

    pub fn assertive(mut self) -> Self {
        self.politeness = Politeness::Assertive;
        self
    }

    pub fn announce(&mut self, message: &str) {
        self.messages.push(message.to_string());
    }

    pub fn clear(&mut self) {
        self.messages.clear();
    }

    pub fn last(&self) -> Option<&str> {
        self.messages.last().map(|s| s.as_str())
    }
}

impl Default for AnnounceHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_announce_adds_message() {
        let mut hook = AnnounceHook::new();
        hook.announce("Saved");
        assert_eq!(hook.last(), Some("Saved"));
    }
}
