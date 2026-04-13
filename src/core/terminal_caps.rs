//! Image protocol capability detection.

use std::env;
use std::sync::Mutex;

/// Image protocol type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageProtocol {
    KittyPlaceholder,
    Kitty,
    Iterm2,
    Sextant3Color,
    Sextant,
    QuarterBlock,
    HalfBlock,
    None,
}

/// Terminal image capabilities.
#[derive(Debug, Clone)]
pub struct TerminalImageCaps {
    pub best_protocol: ImageProtocol,
    pub supports_kitty_graphics: bool,
    pub supports_kitty_placeholders: bool,
    pub supports_iterm2: bool,
    pub supports_colored_underline: bool,
    pub supports_sextant: bool,
}

static CACHED_CAPS: Mutex<Option<TerminalImageCaps>> = Mutex::new(None);

/// Detect the terminal's image rendering capabilities.
pub fn detect_image_caps() -> TerminalImageCaps {
    if let Ok(guard) = CACHED_CAPS.lock() {
        if let Some(ref caps) = *guard {
            return caps.clone();
        }
    }

    let tp = env::var("TERM_PROGRAM").unwrap_or_default();
    let t = env::var("TERM").unwrap_or_default();
    let kitty_pid = env::var("KITTY_PID").ok();
    let ghostty = env::var("GHOSTTY_RESOURCES_DIR").ok();

    let supports_kitty_graphics =
        kitty_pid.is_some() || t == "xterm-kitty" || tp == "kitty" || ghostty.is_some();
    let supports_kitty_placeholders = supports_kitty_graphics;
    let supports_iterm2 = tp == "iTerm.app"
        || env::var("LC_TERMINAL").unwrap_or_default() == "iTerm2"
        || tp == "WezTerm";
    let supports_colored_underline = supports_kitty_graphics
        || tp == "WezTerm"
        || tp == "Alacritty"
        || t == "foot"
        || t == "foot-extra";
    let supports_sextant = true;

    let best_protocol = if supports_kitty_placeholders {
        ImageProtocol::KittyPlaceholder
    } else if supports_iterm2 {
        ImageProtocol::Iterm2
    } else if supports_colored_underline && supports_sextant {
        ImageProtocol::Sextant3Color
    } else if supports_sextant {
        ImageProtocol::Sextant
    } else {
        ImageProtocol::QuarterBlock
    };

    let caps = TerminalImageCaps {
        best_protocol,
        supports_kitty_graphics,
        supports_kitty_placeholders,
        supports_iterm2,
        supports_colored_underline,
        supports_sextant,
    };

    if let Ok(mut guard) = CACHED_CAPS.lock() {
        *guard = Some(caps.clone());
    }

    caps
}

/// Get the best available image protocol for the current terminal.
pub fn best_image_protocol_detailed() -> ImageProtocol {
    detect_image_caps().best_protocol
}

/// Reset cached detection result (for testing).
pub fn reset_image_caps_cache() {
    if let Ok(mut guard) = CACHED_CAPS.lock() {
        *guard = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_image_caps_returns_something() {
        reset_image_caps_cache();
        let caps = detect_image_caps();
        assert!(!matches!(caps.best_protocol, ImageProtocol::None));
    }
}
