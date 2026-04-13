//! useModeCycler hook.

/// Mode cycler hook for cycling through modes.
pub struct ModeCyclerHook<T: Clone> {
    pub modes: Vec<T>,
    pub current_index: usize,
}

impl<T: Clone> ModeCyclerHook<T> {
    pub fn new(modes: Vec<T>) -> Self {
        Self {
            modes,
            current_index: 0,
        }
    }

    pub fn current(&self) -> Option<&T> {
        self.modes.get(self.current_index)
    }

    pub fn next(&mut self) -> Option<&T> {
        if self.modes.is_empty() {
            return None;
        }
        self.current_index = (self.current_index + 1) % self.modes.len();
        self.modes.get(self.current_index)
    }

    pub fn prev(&mut self) -> Option<&T> {
        if self.modes.is_empty() {
            return None;
        }
        self.current_index = (self.current_index + self.modes.len() - 1) % self.modes.len();
        self.modes.get(self.current_index)
    }

    pub fn set(&mut self, index: usize) {
        if index < self.modes.len() {
            self.current_index = index;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mode_cycler_next() {
        let mut hook = ModeCyclerHook::new(vec!["light", "dark", "auto"]);
        hook.next();
        assert_eq!(hook.current(), Some(&"dark"));
    }

    #[test]
    fn test_mode_cycler_wraps() {
        let mut hook = ModeCyclerHook::new(vec!["a", "b"]);
        hook.next();
        hook.next();
        assert_eq!(hook.current(), Some(&"a"));
    }
}
