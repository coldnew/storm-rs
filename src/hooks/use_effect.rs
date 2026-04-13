//! Effect hook - side effect management (Rust equivalent of useEffect).

/// Handle for a registered effect.
pub struct EffectHandle {
    pub id: usize,
    pub cleanup: Option<Box<dyn FnOnce() + Send + Sync>>,
}

/// Effect hook for managing side effects.
pub struct EffectHook {
    effects: Vec<EffectHandle>,
    next_id: usize,
}

impl EffectHook {
    pub fn new() -> Self {
        Self {
            effects: Vec::new(),
            next_id: 0,
        }
    }

    pub fn effect<F>(&mut self, f: F) -> usize
    where
        F: FnOnce() -> Option<Box<dyn FnOnce() + Send + Sync>> + Send + Sync + 'static,
    {
        let id = self.next_id;
        self.next_id += 1;

        if let Some(cleanup) = f() {
            self.effects.push(EffectHandle {
                id,
                cleanup: Some(cleanup),
            });
        }
        id
    }

    pub fn cleanup(&mut self, id: usize) {
        if let Some(idx) = self.effects.iter().position(|e| e.id == id) {
            let handle = self.effects.remove(idx);
            if let Some(cleanup) = handle.cleanup {
                cleanup();
            }
        }
    }

    pub fn cleanup_all(&mut self) {
        for handle in self.effects.drain(..) {
            if let Some(cleanup) = handle.cleanup {
                cleanup();
            }
        }
    }

    pub fn effect_count(&self) -> usize {
        self.effects.len()
    }
}

impl Default for EffectHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn test_effect_hook() {
        let mut hook = EffectHook::new();
        let id = hook.effect(|| None);
        assert_eq!(hook.effect_count(), 0);

        let ran = std::sync::Arc::new(AtomicBool::new(false));
        let ran_clone = ran.clone();
        let id2 = hook.effect(move || {
            let r = ran_clone.clone();
            Some(Box::new(move || {
                r.store(true, Ordering::SeqCst);
            }))
        });
        assert_eq!(hook.effect_count(), 1);

        hook.cleanup(id2);
        assert!(ran.load(Ordering::SeqCst));
        assert_eq!(hook.effect_count(), 0);
    }
}
