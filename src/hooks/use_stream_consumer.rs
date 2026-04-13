//! useStreamConsumer hook.

/// Stream consumer hook for consuming items from a stream.
pub struct StreamConsumerHook {
    pub items: Vec<String>,
    pub consumed_count: usize,
}

impl StreamConsumerHook {
    pub fn new(items: Vec<String>) -> Self {
        Self {
            items,
            consumed_count: 0,
        }
    }

    pub fn consume_next(&mut self) -> Option<&str> {
        if self.consumed_count < self.items.len() {
            let idx = self.consumed_count;
            self.consumed_count += 1;
            Some(&self.items[idx])
        } else {
            None
        }
    }

    pub fn remaining(&self) -> usize {
        self.items.len().saturating_sub(self.consumed_count)
    }

    pub fn is_exhausted(&self) -> bool {
        self.consumed_count >= self.items.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stream_consumer() {
        let mut hook = StreamConsumerHook::new(vec!["a".into(), "b".into(), "c".into()]);
        assert_eq!(hook.consume_next(), Some("a"));
        assert_eq!(hook.consume_next(), Some("b"));
        assert_eq!(hook.remaining(), 1);
        hook.consume_next();
        assert!(hook.is_exhausted());
        assert_eq!(hook.consume_next(), None);
    }
}
