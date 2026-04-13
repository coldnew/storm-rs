//! useKeyChord hook.

/// Key chord hook for multi-key shortcuts.
pub struct KeyChordHook {
    pub buffer: Vec<String>,
    pub timeout_ms: u64,
    pub elapsed_ms: u64,
}

impl KeyChordHook {
    pub fn new(timeout_ms: u64) -> Self {
        Self {
            buffer: Vec::new(),
            timeout_ms,
            elapsed_ms: 0,
        }
    }

    pub fn press(&mut self, key: &str) {
        self.buffer.push(key.to_string());
        self.elapsed_ms = 0;
    }

    pub fn tick(&mut self, delta_ms: u64) {
        self.elapsed_ms += delta_ms;
        if self.elapsed_ms >= self.timeout_ms {
            self.buffer.clear();
        }
    }

    pub fn matches(&self, chord: &[&str]) -> bool {
        self.buffer.len() == chord.len()
            && self.buffer.iter().zip(chord.iter()).all(|(a, b)| a == *b)
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
    }

    pub fn current_chord(&self) -> String {
        self.buffer.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_chord_match() {
        let mut hook = KeyChordHook::new(500);
        hook.press("Ctrl+K");
        hook.press("Ctrl+B");
        assert!(hook.matches(&["Ctrl+K", "Ctrl+B"]));
    }

    #[test]
    fn test_key_chord_timeout() {
        let mut hook = KeyChordHook::new(500);
        hook.press("Ctrl+K");
        hook.tick(600);
        assert!(hook.buffer.is_empty());
    }
}
