//! Input module for handling keyboard, mouse, and paste events.

pub mod keyboard;
pub mod manager;
pub mod mouse;
pub mod types;

pub use keyboard::parse_keys;
pub use manager::InputManager;
pub use mouse::{is_incomplete_mouse_sequence, parse_mouse_sequence};
pub use types::{InputEvent, KeyEvent, KeyName, MouseAction, MouseButton, MouseEvent, PasteEvent};
