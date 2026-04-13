//! useBatchAction hook.

/// Batch action hook for accumulating and applying actions.
pub struct BatchActionHook<T> {
    pub pending: Vec<T>,
    pub applied: Vec<T>,
    pub max_batch_size: usize,
}

impl<T: Clone> BatchActionHook<T> {
    pub fn new(max_batch_size: usize) -> Self {
        Self {
            pending: Vec::new(),
            applied: Vec::new(),
            max_batch_size,
        }
    }

    pub fn add(&mut self, action: T) {
        self.pending.push(action);
        if self.pending.len() >= self.max_batch_size {
            self.flush();
        }
    }

    pub fn flush(&mut self) {
        let batch: Vec<_> = self.pending.drain(..).collect();
        self.applied.extend(batch);
    }

    pub fn clear(&mut self) {
        self.pending.clear();
        self.applied.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_batch_auto_flush() {
        let mut hook = BatchActionHook::new(2);
        hook.add("a");
        hook.add("b");
        assert!(hook.pending.is_empty());
        assert_eq!(hook.applied.len(), 2);
    }

    #[test]
    fn test_batch_manual_flush() {
        let mut hook = BatchActionHook::new(10);
        hook.add("a");
        hook.add("b");
        hook.flush();
        assert_eq!(hook.applied.len(), 2);
    }
}
