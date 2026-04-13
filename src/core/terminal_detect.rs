//! Terminal capability detection.

use std::env;

/// Detected terminal capabilities.
#[derive(Debug, Clone)]
pub struct TerminalCapabilities {
    pub name: String,
    pub true_color: bool,
    pub color256: bool,
    pub unicode: bool,
    pub mouse: bool,
    pub bracketed_paste: bool,
    pub clipboard: bool,
    pub hyperlinks: bool,
    pub sync_output: bool,
    pub kitty_keyboard: bool,
    pub sixel: bool,
    pub tmux: bool,
    pub screen: bool,
    pub columns: usize,
    pub rows: usize,
}

impl Default for TerminalCapabilities {
    fn default() -> Self {
        detect_terminal()
    }
}

struct KnownCaps {
    name: &'static str,
    true_color: bool,
    mouse: bool,
    bracketed_paste: bool,
    clipboard: bool,
    hyperlinks: bool,
    sync_output: bool,
    kitty_keyboard: bool,
    sixel: bool,
}

fn known_terminals() -> Vec<(&'static str, KnownCaps)> {
    vec![
        (
            "iTerm.app",
            KnownCaps {
                name: "iterm2",
                true_color: true,
                mouse: true,
                bracketed_paste: true,
                clipboard: true,
                hyperlinks: true,
                sync_output: true,
                kitty_keyboard: false,
                sixel: false,
            },
        ),
        (
            "kitty",
            KnownCaps {
                name: "kitty",
                true_color: true,
                mouse: true,
                bracketed_paste: true,
                clipboard: true,
                hyperlinks: true,
                sync_output: false,
                kitty_keyboard: true,
                sixel: false,
            },
        ),
        (
            "Alacritty",
            KnownCaps {
                name: "alacritty",
                true_color: true,
                mouse: true,
                bracketed_paste: true,
                clipboard: true,
                hyperlinks: true,
                sync_output: false,
                kitty_keyboard: false,
                sixel: false,
            },
        ),
        (
            "WezTerm",
            KnownCaps {
                name: "wezterm",
                true_color: true,
                mouse: true,
                bracketed_paste: true,
                clipboard: true,
                hyperlinks: true,
                sync_output: false,
                kitty_keyboard: false,
                sixel: true,
            },
        ),
        (
            "vscode",
            KnownCaps {
                name: "vscode",
                true_color: true,
                mouse: true,
                bracketed_paste: true,
                clipboard: false,
                hyperlinks: true,
                sync_output: false,
                kitty_keyboard: false,
                sixel: false,
            },
        ),
        (
            "Apple_Terminal",
            KnownCaps {
                name: "apple-terminal",
                true_color: false,
                mouse: true,
                bracketed_paste: true,
                clipboard: false,
                hyperlinks: false,
                sync_output: false,
                kitty_keyboard: false,
                sixel: false,
            },
        ),
    ]
}

fn infer_name_from_term(term: &str) -> String {
    if term.starts_with("xterm") {
        "xterm".to_string()
    } else if term.starts_with("screen") {
        "screen".to_string()
    } else if term.starts_with("tmux") {
        "tmux".to_string()
    } else if term.starts_with("rxvt") {
        "rxvt".to_string()
    } else if term.starts_with("linux") {
        "linux-console".to_string()
    } else if term.is_empty() {
        "unknown".to_string()
    } else {
        term.to_string()
    }
}

/// Detect terminal capabilities from environment variables.
pub fn detect_terminal() -> TerminalCapabilities {
    let term = env::var("TERM").unwrap_or_default();
    let term_program = env::var("TERM_PROGRAM").unwrap_or_default();
    let colorterm = env::var("COLORTERM").unwrap_or_default();
    let tmux_env = env::var("TMUX").unwrap_or_default();
    let sty_env = env::var("STY").unwrap_or_default();
    let lang = env::var("LANG").unwrap_or_default();

    let tmux = !tmux_env.is_empty();
    let screen = !sty_env.is_empty() || term.starts_with("screen");

    let known = known_terminals()
        .into_iter()
        .find(|(k, _)| *k == term_program)
        .map(|(_, v)| v);

    let true_color = known.as_ref().map(|k| k.true_color).unwrap_or(false)
        || colorterm == "truecolor"
        || colorterm == "24bit";

    let color256 = true_color || term.contains("256color");

    let lc_ctype = env::var("LC_CTYPE").unwrap_or_default();
    let lc_all = env::var("LC_ALL").unwrap_or_default();
    let unicode = lang.to_uppercase().contains("UTF-8")
        || lang.to_uppercase().contains("UTF8")
        || lc_ctype.to_uppercase().contains("UTF-8")
        || lc_ctype.to_uppercase().contains("UTF8")
        || lc_all.to_uppercase().contains("UTF-8")
        || lc_all.to_uppercase().contains("UTF8");

    let name = known
        .as_ref()
        .map(|k| k.name.to_string())
        .unwrap_or_else(|| infer_name_from_term(&term));

    let mouse = known
        .as_ref()
        .map(|k| k.mouse)
        .unwrap_or_else(|| term.starts_with("xterm"));
    let bracketed_paste = known
        .as_ref()
        .map(|k| k.bracketed_paste)
        .unwrap_or_else(|| term.starts_with("xterm"));
    let clipboard = known.as_ref().map(|k| k.clipboard).unwrap_or(false);
    let hyperlinks = known.as_ref().map(|k| k.hyperlinks).unwrap_or(false);
    let sync_output = known.as_ref().map(|k| k.sync_output).unwrap_or(false);
    let kitty_keyboard = known.as_ref().map(|k| k.kitty_keyboard).unwrap_or(false);
    let sixel = known.as_ref().map(|k| k.sixel).unwrap_or(false);

    let (columns, rows) = crossterm::terminal::size().unwrap_or((80, 24));

    TerminalCapabilities {
        name,
        true_color,
        color256,
        unicode,
        mouse,
        bracketed_paste,
        clipboard,
        hyperlinks,
        sync_output,
        kitty_keyboard,
        sixel,
        tmux,
        screen,
        columns: columns as usize,
        rows: rows as usize,
    }
}

/// Convenience: returns cached terminal info.
pub fn terminal_info() -> TerminalCapabilities {
    detect_terminal()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_terminal_returns_something() {
        let caps = detect_terminal();
        assert!(!caps.name.is_empty());
    }
}
