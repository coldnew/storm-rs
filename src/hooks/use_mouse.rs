//! useMouse hook.

/// Mouse hook for mouse event handling.
pub struct MouseHook {
    pub last_x: usize,
    pub last_y: usize,
    pub is_pressed: bool,
    pub button: Option<u8>,
    pub is_hovering: bool,
    pub drag_start: Option<(usize, usize)>,
}

impl MouseHook {
    pub fn new() -> Self {
        Self {
            last_x: 0,
            last_y: 0,
            is_pressed: false,
            button: None,
            is_hovering: false,
            drag_start: None,
        }
    }

    pub fn on_move(&mut self, x: usize, y: usize) {
        self.last_x = x;
        self.last_y = y;
        self.is_hovering = true;
    }

    pub fn on_press(&mut self, x: usize, y: usize, button: u8) {
        self.is_pressed = true;
        self.button = Some(button);
        self.drag_start = Some((x, y));
        self.last_x = x;
        self.last_y = y;
    }

    pub fn on_release(&mut self, x: usize, y: usize) {
        self.is_pressed = false;
        self.button = None;
        self.last_x = x;
        self.last_y = y;
    }

    pub fn on_leave(&mut self) {
        self.is_hovering = false;
    }

    pub fn drag_delta(&self) -> Option<(isize, isize)> {
        self.drag_start.map(|(sx, sy)| {
            (
                self.last_x as isize - sx as isize,
                self.last_y as isize - sy as isize,
            )
        })
    }
}

impl Default for MouseHook {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mouse_press_release() {
        let mut hook = MouseHook::new();
        hook.on_press(10, 5, 0);
        assert!(hook.is_pressed);
        hook.on_release(12, 5);
        assert!(!hook.is_pressed);
        assert_eq!(hook.drag_delta(), Some((2, 0)));
    }
}
