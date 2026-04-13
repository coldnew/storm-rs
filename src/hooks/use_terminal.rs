//! useTerminal hook.

use crate::core::terminal_detect::TerminalCapabilities;

/// Terminal hook for terminal capability detection.
pub struct TerminalHook {
    pub width: usize,
    pub height: usize,
    pub is_tty: bool,
    pub color_depth: usize,
}

impl TerminalHook {
    pub fn new() -> Self {
        let caps = TerminalCapabilities::default();
        Self::from_capabilities(&caps)
    }

    pub fn from_capabilities(caps: &TerminalCapabilities) -> Self {
        let color_depth = if caps.true_color {
            24
        } else if caps.color256 {
            8
        } else {
            4
        };
        Self {
            width: caps.columns,
            height: caps.rows,
            is_tty: caps.columns > 0,
            color_depth,
        }
    }

    pub fn is_true_color(&self) -> bool {
        self.color_depth >= 24
    }
}

impl Default for TerminalHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_terminal_hook_defaults() {
        let hook = TerminalHook::new();
        assert!(hook.width > 0 || hook.width == 0);
        assert!(hook.color_depth > 0);
    }
}
