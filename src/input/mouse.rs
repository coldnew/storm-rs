//! Mouse input parser for ANSI escape sequences.

use crate::input::types::{MouseAction, MouseButton, MouseEvent};

/// Parse a mouse event from CSI M sequence.
pub fn parse_mouse_sequence(input: &[u8]) -> Option<MouseEvent> {
    // CSI M <btn> <x> <y>
    // Input should be: [0x1b, b'[', b'M', btn, x, y]
    if input.len() < 6 || input[0] != 0x1B || input[1] != b'[' || input[2] != b'M' {
        return None;
    }

    let btn_byte = input[3];
    let x = input[4].saturating_sub(33) as usize;
    let y = input[5].saturating_sub(33) as usize;

    let (button, action) = decode_mouse_button(btn_byte);

    Some(MouseEvent {
        x,
        y,
        button,
        action,
        ctrl: btn_byte & 0x10 != 0,
        alt: btn_byte & 0x08 != 0,
        shift: btn_byte & 0x04 != 0,
    })
}

/// Check if a byte sequence is an incomplete mouse event.
pub fn is_incomplete_mouse_sequence(input: &[u8]) -> bool {
    if input.len() < 2 {
        return false;
    }

    if input[input.len() - 2] == 0x1B && input[input.len() - 1] == b'[' {
        return true; // CSI start
    }

    if input.len() >= 3
        && input[input.len() - 3] == 0x1B
        && input[input.len() - 2] == b'['
        && input[input.len() - 1] == b'M'
    {
        return true; // CSI M start, waiting for data
    }

    false
}

/// Decode mouse button byte into button type and action.
fn decode_mouse_button(btn: u8) -> (MouseButton, MouseAction) {
    // Basic XTERM: base is 0x20 (32). Button bits are in lower 2 bits.
    // Motion bit is bit 5 (0x20) in extended mode, but in basic mode
    // 0x20 is the base offset, not a motion indicator.
    // We check for SGR extended motion (0x20 combined with specific patterns)
    // vs basic protocol.

    // Check for scroll wheel first (values >= 0x40)
    if btn == 0x40 || btn == 0x60 {
        return (MouseButton::WheelUp, MouseAction::Press);
    }
    if btn == 0x41 || btn == 0x61 {
        return (MouseButton::WheelDown, MouseAction::Press);
    }
    if btn == 0x42 || btn == 0x62 {
        return (MouseButton::WheelLeft, MouseAction::Press);
    }
    if btn == 0x43 || btn == 0x63 {
        return (MouseButton::WheelRight, MouseAction::Press);
    }

    // In basic protocol, subtract base offset
    let base = btn;
    let button_bits = base & 0x03;
    // Motion is indicated by button value 3 with bit 5 set in extended mode
    let motion_bit = (base & 0x40) != 0;

    if motion_bit {
        let button = match button_bits {
            0 => MouseButton::Left,
            1 => MouseButton::Middle,
            2 => MouseButton::Right,
            3 => MouseButton::None,
            _ => MouseButton::None,
        };
        return (button, MouseAction::Drag);
    }

    match button_bits {
        0 => (MouseButton::Left, MouseAction::Press),
        1 => (MouseButton::Middle, MouseAction::Press),
        2 => (MouseButton::Right, MouseAction::Press),
        3 => (MouseButton::None, MouseAction::Release),
        _ => (MouseButton::None, MouseAction::Press),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_left_click() {
        // CSI M <0x20> <0x21> <0x21> = button 0, x=0, y=0
        let input = b"\x1b[M\x20\x21\x21";
        let event = parse_mouse_sequence(input).unwrap();
        assert_eq!(event.button, MouseButton::Left);
        assert_eq!(event.action, MouseAction::Press);
        assert_eq!(event.x, 0);
        assert_eq!(event.y, 0);
    }

    #[test]
    fn test_parse_wheel_up() {
        let input = b"\x1b[M@\x21\x21";
        let event = parse_mouse_sequence(input).unwrap();
        assert_eq!(event.button, MouseButton::WheelUp);
    }

    #[test]
    fn test_parse_wheel_down() {
        let input = b"\x1b[M\x41\x21\x21";
        let event = parse_mouse_sequence(input).unwrap();
        assert_eq!(event.button, MouseButton::WheelDown);
    }

    #[test]
    fn test_parse_right_click() {
        let input = b"\x1b[M\x22\x25\x28";
        let event = parse_mouse_sequence(input).unwrap();
        assert_eq!(event.button, MouseButton::Right);
        assert_eq!(event.x, 4);
        assert_eq!(event.y, 7);
    }

    #[test]
    fn test_incomplete_mouse() {
        assert!(is_incomplete_mouse_sequence(b"\x1b["));
        assert!(is_incomplete_mouse_sequence(b"\x1b[M"));
        assert!(!is_incomplete_mouse_sequence(b"\x1b[A"));
    }
}
