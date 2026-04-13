//! Input event types for keyboard, mouse, and paste events.

/// Represents a key event from keyboard input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyEvent {
    pub name: KeyName,
    pub char: Option<char>,
    pub code: Option<String>,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
    pub sequence: String,
}

impl KeyEvent {
    pub fn is_ctrl_c(&self) -> bool {
        self.ctrl && self.name == KeyName::Char('c')
    }

    pub fn is_escape(&self) -> bool {
        self.name == KeyName::Escape
    }

    pub fn is_enter(&self) -> bool {
        self.name == KeyName::Enter
    }

    pub fn is_backspace(&self) -> bool {
        self.name == KeyName::Backspace
    }

    pub fn is_delete(&self) -> bool {
        self.name == KeyName::Delete
    }

    pub fn is_tab(&self) -> bool {
        self.name == KeyName::Tab
    }

    pub fn is_shift_tab(&self) -> bool {
        self.shift && self.name == KeyName::Tab
    }

    pub fn matches(&self, key: &str, ctrl: bool, alt: bool, shift: bool) -> bool {
        let key_match = match self.name {
            KeyName::Char(c) => key.eq_ignore_ascii_case(&c.to_string()),
            KeyName::Up => key.eq_ignore_ascii_case("up"),
            KeyName::Down => key.eq_ignore_ascii_case("down"),
            KeyName::Left => key.eq_ignore_ascii_case("left"),
            KeyName::Right => key.eq_ignore_ascii_case("right"),
            KeyName::Escape => key.eq_ignore_ascii_case("escape"),
            KeyName::Enter => key.eq_ignore_ascii_case("enter"),
            KeyName::Backspace => key.eq_ignore_ascii_case("backspace"),
            KeyName::Delete => key.eq_ignore_ascii_case("delete"),
            KeyName::Tab => key.eq_ignore_ascii_case("tab"),
            KeyName::F1 => key.eq_ignore_ascii_case("f1"),
            KeyName::F2 => key.eq_ignore_ascii_case("f2"),
            KeyName::F3 => key.eq_ignore_ascii_case("f3"),
            KeyName::F4 => key.eq_ignore_ascii_case("f4"),
            KeyName::F5 => key.eq_ignore_ascii_case("f5"),
            KeyName::F6 => key.eq_ignore_ascii_case("f6"),
            KeyName::F7 => key.eq_ignore_ascii_case("f7"),
            KeyName::F8 => key.eq_ignore_ascii_case("f8"),
            KeyName::F9 => key.eq_ignore_ascii_case("f9"),
            KeyName::F10 => key.eq_ignore_ascii_case("f10"),
            KeyName::F11 => key.eq_ignore_ascii_case("f11"),
            KeyName::F12 => key.eq_ignore_ascii_case("f12"),
            KeyName::Home => key.eq_ignore_ascii_case("home"),
            KeyName::End => key.eq_ignore_ascii_case("end"),
            KeyName::PageUp => key.eq_ignore_ascii_case("pageup"),
            KeyName::PageDown => key.eq_ignore_ascii_case("pagedown"),
            KeyName::Insert => key.eq_ignore_ascii_case("insert"),
            KeyName::Space => key.eq_ignore_ascii_case("space"),
            KeyName::PrintScreen => key.eq_ignore_ascii_case("printscreen"),
            KeyName::CapsLock => key.eq_ignore_ascii_case("capslock"),
            KeyName::ScrollLock => key.eq_ignore_ascii_case("scrolllock"),
            KeyName::NumLock => key.eq_ignore_ascii_case("numlock"),
            KeyName::Pause => key.eq_ignore_ascii_case("pause"),
            KeyName::Menu => key.eq_ignore_ascii_case("menu"),
            _ => false,
        };

        key_match && self.ctrl == ctrl && self.alt == alt && self.shift == shift
    }
}

/// Represents a key name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum KeyName {
    Char(char),
    Up,
    Down,
    Left,
    Right,
    Escape,
    Enter,
    Backspace,
    Delete,
    Tab,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    Home,
    End,
    PageUp,
    PageDown,
    Insert,
    Space,
    PrintScreen,
    CapsLock,
    ScrollLock,
    NumLock,
    Pause,
    Menu,
    Unknown,
}

/// Represents a mouse event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MouseEvent {
    pub x: usize,
    pub y: usize,
    pub button: MouseButton,
    pub action: MouseAction,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

/// Mouse button types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Middle,
    Right,
    WheelUp,
    WheelDown,
    WheelLeft,
    WheelRight,
    None,
}

/// Mouse action types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseAction {
    Press,
    Release,
    Move,
    Drag,
}

/// Represents a paste event.
#[derive(Debug, Clone)]
pub struct PasteEvent {
    pub text: String,
}

/// Input event enum.
#[derive(Debug, Clone)]
pub enum InputEvent {
    Key(KeyEvent),
    Mouse(MouseEvent),
    Paste(PasteEvent),
    Resize(usize, usize),
}
