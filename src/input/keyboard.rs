//! Keyboard input parser for ANSI escape sequences.

use crate::input::types::{KeyEvent, KeyName};

/// Parse keyboard input bytes into key events.
pub fn parse_keys(input: &[u8]) -> Vec<KeyEvent> {
    let mut events = Vec::new();
    let mut i = 0;

    while i < input.len() {
        if input[i] == 0x1B {
            // ESC sequence
            if i + 1 >= input.len() {
                // Lone ESC - might be incomplete, treat as escape
                events.push(KeyEvent {
                    name: KeyName::Escape,
                    char: None,
                    code: None,
                    ctrl: false,
                    alt: false,
                    shift: false,
                    meta: false,
                    sequence: String::from("\x1b"),
                });
                i += 1;
                continue;
            }

            if input[i + 1] == 0x1B {
                // Double ESC - treat as single escape
                events.push(KeyEvent {
                    name: KeyName::Escape,
                    char: None,
                    code: None,
                    ctrl: false,
                    alt: false,
                    shift: false,
                    meta: false,
                    sequence: String::from("\x1b\x1b"),
                });
                i += 2;
                continue;
            }

            if input[i + 1] == b'[' {
                // CSI sequence
                if let Some((event, len)) = parse_csi(&input[i..]) {
                    events.push(event);
                    i += len;
                    continue;
                }
                // Incomplete CSI
                events.push(KeyEvent {
                    name: KeyName::Escape,
                    char: None,
                    code: None,
                    ctrl: false,
                    alt: false,
                    shift: false,
                    meta: false,
                    sequence: String::from("\x1b["),
                });
                i += 2;
                continue;
            }

            if input[i + 1] == b'O' {
                // SS3 sequence
                if let Some((event, len)) = parse_ss3(&input[i..]) {
                    events.push(event);
                    i += len;
                    continue;
                }
                i += 2;
                continue;
            }

            // Alt+key
            if input.len() > i + 1 {
                let ch = input[i + 1] as char;
                events.push(KeyEvent {
                    name: KeyName::Char(ch),
                    char: Some(ch),
                    code: Some(ch.to_string()),
                    ctrl: false,
                    alt: true,
                    shift: ch.is_uppercase(),
                    meta: false,
                    sequence: format!("\x1b{}", ch),
                });
                i += 2;
                continue;
            }

            events.push(KeyEvent {
                name: KeyName::Escape,
                char: None,
                code: None,
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: String::from("\x1b"),
            });
            i += 1;
        } else if input[i] == 0x7F {
            // DEL = Backspace
            events.push(KeyEvent {
                name: KeyName::Backspace,
                char: None,
                code: Some("Backspace".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: String::from("\x7f"),
            });
            i += 1;
        } else if input[i] < 0x20 {
            // Control character
            let (name, ch) = match input[i] {
                0x00 => (KeyName::Char('@'), Some('@')),
                0x01 => (KeyName::Char('a'), Some('a')),
                0x02 => (KeyName::Char('b'), Some('b')),
                0x03 => (KeyName::Char('c'), Some('c')),
                0x04 => (KeyName::Char('d'), Some('d')),
                0x05 => (KeyName::Char('e'), Some('e')),
                0x06 => (KeyName::Char('f'), Some('f')),
                0x07 => (KeyName::Char('g'), Some('g')),
                0x08 => (KeyName::Backspace, Some('\x08')),
                0x09 => (KeyName::Tab, Some('\t')),
                0x0A => (KeyName::Char('j'), Some('\n')),
                0x0B => (KeyName::Char('k'), Some('\x0b')),
                0x0C => (KeyName::Char('l'), Some('\x0c')),
                0x0D => (KeyName::Enter, Some('\r')),
                0x0E => (KeyName::Char('n'), Some('\x0e')),
                0x0F => (KeyName::Char('o'), Some('\x0f')),
                0x10 => (KeyName::Char('p'), Some('\x10')),
                0x11 => (KeyName::Char('q'), Some('\x11')),
                0x12 => (KeyName::Char('r'), Some('\x12')),
                0x13 => (KeyName::Char('s'), Some('\x13')),
                0x14 => (KeyName::Char('t'), Some('\x14')),
                0x15 => (KeyName::Char('u'), Some('\x15')),
                0x16 => (KeyName::Char('v'), Some('\x16')),
                0x17 => (KeyName::Char('w'), Some('\x17')),
                0x18 => (KeyName::Char('x'), Some('\x18')),
                0x19 => (KeyName::Char('y'), Some('\x19')),
                0x1A => (KeyName::Char('z'), Some('\x1a')),
                0x1B => (KeyName::Escape, None),
                0x1C => (KeyName::Char('\\'), Some('\\')),
                0x1D => (KeyName::Char(']'), Some(']')),
                0x1E => (KeyName::Char('^'), Some('^')),
                0x1F => (KeyName::Char('_'), Some('_')),
                _ => (KeyName::Unknown, None),
            };

            events.push(KeyEvent {
                name,
                char: ch,
                code: ch.map(|c| c.to_string()),
                ctrl: true,
                alt: false,
                shift: false,
                meta: false,
                sequence: String::from_utf8_lossy(&input[i..i + 1]).to_string(),
            });
            i += 1;
        } else {
            // Normal UTF-8 character
            let (ch, len) = decode_utf8_char(&input[i..]);
            if let Some(ch) = ch {
                events.push(KeyEvent {
                    name: KeyName::Char(ch),
                    char: Some(ch),
                    code: Some(ch.to_string()),
                    ctrl: false,
                    alt: false,
                    shift: ch.is_uppercase(),
                    meta: false,
                    sequence: String::from_utf8_lossy(&input[i..i + len]).to_string(),
                });
                i += len;
            } else {
                i += 1;
            }
        }
    }

    events
}

/// Decode a UTF-8 character from bytes.
fn decode_utf8_char(bytes: &[u8]) -> (Option<char>, usize) {
    if bytes.is_empty() {
        return (None, 0);
    }

    let first = bytes[0];
    let len = if first < 0x80 {
        1
    } else if first & 0xE0 == 0xC0 {
        2
    } else if first & 0xF0 == 0xE0 {
        3
    } else if first & 0xF8 == 0xF0 {
        4
    } else {
        return (None, 1);
    };

    if bytes.len() < len {
        return (None, 0);
    }

    match std::str::from_utf8(&bytes[..len]) {
        Ok(s) => (s.chars().next(), len),
        Err(_) => (None, 1),
    }
}

/// Parse a CSI (Control Sequence Introducer) sequence.
fn parse_csi(input: &[u8]) -> Option<(KeyEvent, usize)> {
    if input.len() < 3 || input[0] != 0x1B || input[1] != b'[' {
        return None;
    }

    let mut i = 2;
    let mut params: Vec<u32> = Vec::new();
    let mut current_param: u32 = 0;
    let mut has_param = false;

    // Parse parameters
    while i < input.len() {
        let b = input[i];
        if b >= b'0' && b <= b'9' {
            current_param = current_param * 10 + (b - b'0') as u32;
            has_param = true;
            i += 1;
        } else if b == b';' {
            params.push(current_param);
            current_param = 0;
            has_param = false;
            i += 1;
        } else if b >= 0x40 && b <= 0x7E {
            // Final byte
            if has_param {
                params.push(current_param);
            }
            return finalize_csi(&params, b, i + 1);
        } else if b == b':' {
            // Extended parameter
            params.push(current_param);
            current_param = 0;
            has_param = false;
            i += 1;
        } else {
            return None; // Invalid
        }
    }

    None // Incomplete
}

/// Finalize CSI sequence parsing.
fn finalize_csi(params: &[u32], final_byte: u8, len: usize) -> Option<(KeyEvent, usize)> {
    match final_byte {
        b'A' => Some((
            KeyEvent {
                name: KeyName::Up,
                char: None,
                code: Some("Up".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: format!(
                    "\x1b[{}A",
                    params
                        .iter()
                        .map(|p| p.to_string())
                        .collect::<Vec<_>>()
                        .join(";")
                ),
            },
            len,
        )),
        b'B' => Some((
            KeyEvent {
                name: KeyName::Down,
                char: None,
                code: Some("Down".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: format!(
                    "\x1b[{}B",
                    params
                        .iter()
                        .map(|p| p.to_string())
                        .collect::<Vec<_>>()
                        .join(";")
                ),
            },
            len,
        )),
        b'C' => Some((
            KeyEvent {
                name: KeyName::Right,
                char: None,
                code: Some("Right".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: format!(
                    "\x1b[{}C",
                    params
                        .iter()
                        .map(|p| p.to_string())
                        .collect::<Vec<_>>()
                        .join(";")
                ),
            },
            len,
        )),
        b'D' => Some((
            KeyEvent {
                name: KeyName::Left,
                char: None,
                code: Some("Left".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: format!(
                    "\x1b[{}D",
                    params
                        .iter()
                        .map(|p| p.to_string())
                        .collect::<Vec<_>>()
                        .join(";")
                ),
            },
            len,
        )),
        b'H' => Some((
            KeyEvent {
                name: KeyName::Home,
                char: None,
                code: Some("Home".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: format!(
                    "\x1b[{}H",
                    params
                        .iter()
                        .map(|p| p.to_string())
                        .collect::<Vec<_>>()
                        .join(";")
                ),
            },
            len,
        )),
        b'F' => Some((
            KeyEvent {
                name: KeyName::End,
                char: None,
                code: Some("End".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: format!(
                    "\x1b[{}F",
                    params
                        .iter()
                        .map(|p| p.to_string())
                        .collect::<Vec<_>>()
                        .join(";")
                ),
            },
            len,
        )),
        b'Z' => Some((
            KeyEvent {
                name: KeyName::Tab,
                char: None,
                code: Some("Tab".to_string()),
                ctrl: false,
                alt: false,
                shift: true,
                meta: false,
                sequence: String::from("\x1b[Z"),
            },
            len,
        )),
        b'~' => {
            // Extended key codes
            let code = params.first().copied().unwrap_or(0);
            let (name, code_str) = match code {
                2 => (KeyName::Insert, "Insert"),
                3 => (KeyName::Delete, "Delete"),
                5 => (KeyName::PageUp, "PageUp"),
                6 => (KeyName::PageDown, "PageDown"),
                7 => (KeyName::Home, "Home"),
                8 => (KeyName::End, "End"),
                11 => (KeyName::F1, "F1"),
                12 => (KeyName::F2, "F2"),
                13 => (KeyName::F3, "F3"),
                14 => (KeyName::F4, "F4"),
                15 => (KeyName::F5, "F5"),
                17 => (KeyName::F6, "F6"),
                18 => (KeyName::F7, "F7"),
                19 => (KeyName::F8, "F8"),
                20 => (KeyName::F9, "F9"),
                21 => (KeyName::F10, "F10"),
                23 => (KeyName::F11, "F11"),
                24 => (KeyName::F12, "F12"),
                _ => (KeyName::Unknown, "Unknown"),
            };

            Some((
                KeyEvent {
                    name,
                    char: None,
                    code: Some(code_str.to_string()),
                    ctrl: false,
                    alt: false,
                    shift: false,
                    meta: false,
                    sequence: format!("\x1b[{}~", code),
                },
                len,
            ))
        }
        b'u' => {
            // Kitty keyboard protocol: code;modifiers u
            if params.len() >= 1 {
                let code = params[0];
                let modifiers = if params.len() > 1 { params[1] } else { 1 };

                let (name, ch) = codepoint_to_key(code);

                Some((
                    KeyEvent {
                        name,
                        char: ch,
                        code: ch.map(|c| c.to_string()),
                        ctrl: modifiers & 0x02 != 0,
                        alt: modifiers & 0x04 != 0,
                        shift: modifiers & 0x01 != 0,
                        meta: modifiers & 0x08 != 0,
                        sequence: format!("\x1b[{};{}u", code, modifiers),
                    },
                    len,
                ))
            } else {
                None
            }
        }
        b'I' => Some((
            KeyEvent {
                name: KeyName::Char('I'),
                char: Some('I'),
                code: Some("FocusGained".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: String::from("\x1b[I"),
            },
            len,
        )),
        b'O' => Some((
            KeyEvent {
                name: KeyName::Char('O'),
                char: Some('O'),
                code: Some("FocusLost".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: String::from("\x1b[O"),
            },
            len,
        )),
        b'M' => {
            // Mouse event - handled separately
            None
        }
        _ => None,
    }
}

/// Convert a Unicode codepoint to a KeyName.
fn codepoint_to_key(code: u32) -> (KeyName, Option<char>) {
    if let Some(ch) = char::from_u32(code) {
        (KeyName::Char(ch), Some(ch))
    } else {
        (KeyName::Unknown, None)
    }
}

/// Parse an SS3 (Single Shift 3) sequence.
fn parse_ss3(input: &[u8]) -> Option<(KeyEvent, usize)> {
    if input.len() < 3 || input[0] != 0x1B || input[1] != b'O' {
        return None;
    }

    match input[2] {
        b'A' => Some((
            KeyEvent {
                name: KeyName::Up,
                char: None,
                code: Some("Up".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: String::from("\x1bOA"),
            },
            3,
        )),
        b'B' => Some((
            KeyEvent {
                name: KeyName::Down,
                char: None,
                code: Some("Down".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: String::from("\x1bOB"),
            },
            3,
        )),
        b'C' => Some((
            KeyEvent {
                name: KeyName::Right,
                char: None,
                code: Some("Right".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: String::from("\x1bOC"),
            },
            3,
        )),
        b'D' => Some((
            KeyEvent {
                name: KeyName::Left,
                char: None,
                code: Some("Left".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: String::from("\x1bOD"),
            },
            3,
        )),
        b'H' => Some((
            KeyEvent {
                name: KeyName::Home,
                char: None,
                code: Some("Home".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: String::from("\x1bOH"),
            },
            3,
        )),
        b'F' => Some((
            KeyEvent {
                name: KeyName::End,
                char: None,
                code: Some("End".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: String::from("\x1bOF"),
            },
            3,
        )),
        b'P' => Some((
            KeyEvent {
                name: KeyName::F1,
                char: None,
                code: Some("F1".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: String::from("\x1bOP"),
            },
            3,
        )),
        b'Q' => Some((
            KeyEvent {
                name: KeyName::F2,
                char: None,
                code: Some("F2".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: String::from("\x1bOQ"),
            },
            3,
        )),
        b'R' => Some((
            KeyEvent {
                name: KeyName::F3,
                char: None,
                code: Some("F3".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: String::from("\x1bOR"),
            },
            3,
        )),
        b'S' => Some((
            KeyEvent {
                name: KeyName::F4,
                char: None,
                code: Some("F4".to_string()),
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                sequence: String::from("\x1bOS"),
            },
            3,
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_char() {
        let events = parse_keys(b"a");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].name, KeyName::Char('a'));
    }

    #[test]
    fn test_parse_escape() {
        let events = parse_keys(b"\x1b");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].name, KeyName::Escape);
    }

    #[test]
    fn test_parse_arrow_keys() {
        let events = parse_keys(b"\x1b[A");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].name, KeyName::Up);

        let events = parse_keys(b"\x1b[B");
        assert_eq!(events[0].name, KeyName::Down);

        let events = parse_keys(b"\x1b[C");
        assert_eq!(events[0].name, KeyName::Right);

        let events = parse_keys(b"\x1b[D");
        assert_eq!(events[0].name, KeyName::Left);
    }

    #[test]
    fn test_parse_ctrl_c() {
        let events = parse_keys(&[0x03]);
        assert_eq!(events.len(), 1);
        assert!(events[0].is_ctrl_c());
    }

    #[test]
    fn test_parse_enter() {
        let events = parse_keys(b"\r");
        assert_eq!(events.len(), 1);
        assert!(events[0].is_enter());
    }

    #[test]
    fn test_parse_backspace() {
        let events = parse_keys(&[0x7F]);
        assert_eq!(events.len(), 1);
        assert!(events[0].is_backspace());
    }

    #[test]
    fn test_parse_shift_tab() {
        let events = parse_keys(b"\x1b[Z");
        assert_eq!(events.len(), 1);
        assert!(events[0].is_shift_tab());
    }

    #[test]
    fn test_parse_utf8() {
        let events = parse_keys("你好".as_bytes());
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].name, KeyName::Char('你'));
        assert_eq!(events[1].name, KeyName::Char('好'));
    }
}
