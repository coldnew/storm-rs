//! Measure hook - content size measurement.

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Measure state.
#[derive(Debug, Clone, Default)]
pub struct MeasureState {
    pub width: usize,
    pub height: usize,
    pub natural_width: usize,
    pub natural_height: usize,
}

/// Measure hook for content sizing.
pub struct MeasureHook {
    state: MeasureState,
}

impl MeasureHook {
    pub fn new() -> Self {
        Self {
            state: MeasureState::default(),
        }
    }

    pub fn measure_text(&mut self, text: &str, max_width: usize) -> MeasureState {
        let natural_width = text.width();
        let mut lines = 1;
        let mut current_width = 0;

        for ch in text.chars() {
            let w = ch.width().unwrap_or(1);
            if current_width + w > max_width && max_width > 0 {
                lines += 1;
                current_width = w;
            } else {
                current_width += w;
            }
        }

        self.state = MeasureState {
            width: max_width.min(natural_width),
            height: lines,
            natural_width,
            natural_height: lines,
        };
        self.state.clone()
    }

    pub fn measure_lines(&mut self, line_count: usize, max_width: usize) -> MeasureState {
        self.state = MeasureState {
            width: max_width,
            height: line_count,
            natural_width: max_width,
            natural_height: line_count,
        };
        self.state.clone()
    }

    pub fn state(&self) -> &MeasureState {
        &self.state
    }
}

impl Default for MeasureHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_measure_text() {
        let mut hook = MeasureHook::new();
        let state = hook.measure_text("hello world", 80);
        assert_eq!(state.natural_width, 11);
        assert_eq!(state.natural_height, 1);
    }

    #[test]
    fn test_measure_wrapped_text() {
        let mut hook = MeasureHook::new();
        let state = hook.measure_text("hello world foo bar", 10);
        assert!(state.natural_height >= 2);
    }
}
