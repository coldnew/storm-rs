//! Adaptive terminal configuration.

use super::terminal_detect::TerminalCapabilities;

/// Adaptive configuration based on terminal capabilities.
#[derive(Debug, Clone)]
pub struct AdaptiveConfig {
    pub capabilities: TerminalCapabilities,
    pub clipboard: ClipboardMethod,
    pub image_protocol: AdaptiveImageProtocol,
    pub keyboard_protocol: KeyboardProtocol,
    pub sync_output: bool,
    pub hyperlinks: bool,
    pub color_depth: ColorDepth,
    pub unicode: bool,
    pub mouse: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardMethod {
    Osc52,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdaptiveImageProtocol {
    Kitty,
    Iterm2,
    Sixel,
    Block,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardProtocol {
    Kitty,
    Legacy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorDepth {
    TrueColor,
    C256,
    C16,
    Basic,
}

/// Determine the best image protocol for given capabilities.
pub fn best_image_protocol(caps: &TerminalCapabilities) -> AdaptiveImageProtocol {
    if caps.kitty_keyboard || caps.name == "kitty" {
        AdaptiveImageProtocol::Kitty
    } else if caps.name == "iterm2" {
        AdaptiveImageProtocol::Iterm2
    } else if caps.sixel {
        AdaptiveImageProtocol::Sixel
    } else {
        AdaptiveImageProtocol::Block
    }
}

/// Determine the best keyboard protocol for given capabilities.
pub fn best_keyboard_protocol(caps: &TerminalCapabilities) -> KeyboardProtocol {
    if caps.kitty_keyboard {
        KeyboardProtocol::Kitty
    } else {
        KeyboardProtocol::Legacy
    }
}

/// Determine the best color depth for given capabilities.
pub fn best_color_depth(caps: &TerminalCapabilities) -> ColorDepth {
    if caps.true_color {
        ColorDepth::TrueColor
    } else if caps.color256 {
        ColorDepth::C256
    } else {
        ColorDepth::C16
    }
}

/// Create an adaptive configuration from terminal capabilities.
pub fn create_adaptive_config(caps: TerminalCapabilities) -> AdaptiveConfig {
    AdaptiveConfig {
        clipboard: if caps.clipboard {
            ClipboardMethod::Osc52
        } else {
            ClipboardMethod::None
        },
        image_protocol: best_image_protocol(&caps),
        keyboard_protocol: best_keyboard_protocol(&caps),
        sync_output: caps.sync_output,
        hyperlinks: caps.hyperlinks,
        color_depth: best_color_depth(&caps),
        unicode: caps.unicode,
        mouse: caps.mouse,
        capabilities: caps,
    }
}

/// Return unicode char if supported, otherwise ascii fallback.
pub fn adaptive_char<'a>(unicode: &'a str, ascii: &'a str, caps: &TerminalCapabilities) -> &'a str {
    if caps.unicode {
        unicode
    } else {
        ascii
    }
}

/// Return 6-char border set: TL TR BL BR V H.
pub fn adaptive_border(style: &str, caps: &TerminalCapabilities) -> String {
    if !caps.unicode {
        return "++++-|".to_string();
    }
    match style {
        "round" => "╭╮╰╯│─".to_string(),
        "heavy" => "┏┓┗┛┃━".to_string(),
        "storm" => "╔╗╚╝║═".to_string(),
        _ => "╭╮╰╯│─".to_string(),
    }
}

/// Enable kitty keyboard protocol. Returns a cleanup function string.
pub fn enable_kitty_keyboard() -> Option<String> {
    Some("\x1b[>1u".to_string())
}

/// Enable synchronized output. Returns start sequence, end is "\x1b[?2026l".
pub fn enable_sync_output() -> Option<String> {
    Some("\x1b[?2026h".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::terminal_detect::TerminalCapabilities;

    fn test_caps() -> TerminalCapabilities {
        TerminalCapabilities {
            name: "xterm".to_string(),
            true_color: true,
            color256: true,
            unicode: true,
            mouse: true,
            bracketed_paste: true,
            clipboard: false,
            hyperlinks: false,
            sync_output: false,
            kitty_keyboard: false,
            sixel: false,
            tmux: false,
            screen: false,
            columns: 80,
            rows: 24,
        }
    }

    #[test]
    fn test_create_adaptive_config() {
        let caps = test_caps();
        let config = create_adaptive_config(caps);
        assert_eq!(config.color_depth, ColorDepth::TrueColor);
        assert_eq!(config.keyboard_protocol, KeyboardProtocol::Legacy);
    }

    #[test]
    fn test_adaptive_border() {
        let caps = test_caps();
        let border = adaptive_border("round", &caps);
        assert_eq!(border, "╭╮╰╯│─");
    }

    #[test]
    fn test_adaptive_char() {
        let caps = test_caps();
        assert_eq!(adaptive_char("│", "|", &caps), "│");

        let mut caps_no_unicode = caps;
        caps_no_unicode.unicode = false;
        assert_eq!(adaptive_char("│", "|", &caps_no_unicode), "|");
    }
}
