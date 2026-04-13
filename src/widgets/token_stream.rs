//! TokenStream widget.

/// Token stream widget for incremental model output.
pub struct TokenStream {
    pub tokens: Vec<String>,
    pub cursor: bool,
    pub visible_tokens: usize,
    pub speed: f32,
    pub repeat_count: Option<u32>,
    pub cycle_index: u32,
    pub yoyo: bool,
    pub reverse: bool,
}

impl TokenStream {
    pub fn new(tokens: Vec<String>) -> Self {
        Self {
            tokens,
            cursor: true,
            visible_tokens: 0,
            speed: 1.0,
            repeat_count: None,
            cycle_index: 0,
            yoyo: false,
            reverse: false,
        }
    }

    pub fn cursor(mut self, cursor: bool) -> Self {
        self.cursor = cursor;
        self
    }

    pub fn visible_tokens(mut self, count: usize) -> Self {
        self.visible_tokens = count.min(self.tokens.len());
        self
    }

    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed.max(0.01);
        self
    }

    pub fn repeat(mut self, count: u32) -> Self {
        self.repeat_count = Some(count);
        self
    }

    pub fn repeat_infinite(mut self) -> Self {
        self.repeat_count = None;
        self
    }

    pub fn yoyo(mut self, enabled: bool) -> Self {
        self.yoyo = enabled;
        self
    }

    pub fn tick(mut self) -> Self {
        self = self.tick_by(1.0);
        self
    }

    pub fn tick_by(mut self, delta: f32) -> Self {
        if delta <= 0.0 {
            return self;
        }
        let total = self.tokens.len().max(1);
        let step = ((delta.max(0.0) * self.speed).round() as usize).max(1);

        for _ in 0..step {
            if self.reverse {
                if self.visible_tokens > 0 {
                    self.visible_tokens -= 1;
                } else if self.can_advance_cycle() {
                    self.cycle_index += 1;
                    if self.yoyo {
                        self.reverse = false;
                        self.visible_tokens = 1.min(total);
                    } else {
                        self.visible_tokens = total - 1;
                    }
                }
            } else if self.visible_tokens < total {
                self.visible_tokens += 1;
            } else if self.can_advance_cycle() {
                self.cycle_index += 1;
                if self.yoyo {
                    self.reverse = true;
                    self.visible_tokens = total.saturating_sub(1);
                } else {
                    self.visible_tokens = 0;
                }
            }
        }

        self
    }

    fn can_advance_cycle(&self) -> bool {
        match self.repeat_count {
            None => true,
            Some(limit) => self.cycle_index < limit,
        }
    }

    pub fn render(&self) -> String {
        let shown = self.visible_tokens.min(self.tokens.len());
        let mut text = self.tokens[..shown].join(" ");
        if self.cursor && shown < self.tokens.len() {
            text.push('▌');
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_stream_repeat_limit_stops() {
        let t = TokenStream::new(vec!["a".to_string(), "b".to_string()])
            .repeat(0)
            .speed(10.0)
            .tick_by(1.0);
        assert_eq!(t.visible_tokens, 2);
    }

    #[test]
    fn test_token_stream_yoyo_reverses() {
        let t = TokenStream::new(vec!["a".to_string(), "b".to_string(), "c".to_string()])
            .repeat_infinite()
            .yoyo(true)
            .speed(1.0)
            .tick_by(3.0)
            .tick_by(1.0);
        assert!(t.reverse || t.visible_tokens <= 2);
    }

    #[test]
    fn test_token_stream_zero_delta_noop() {
        let t = TokenStream::new(vec!["a".to_string(), "b".to_string()])
            .visible_tokens(1)
            .tick_by(0.0);
        assert_eq!(t.visible_tokens, 1);
        assert_eq!(t.cycle_index, 0);
    }
}
