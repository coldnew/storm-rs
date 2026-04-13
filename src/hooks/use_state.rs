//! State hook - simple state management (Rust equivalent of useState).

use std::cell::RefCell;
use std::rc::Rc;

/// Reference to a state value with update capability.
pub struct StateRef<T> {
    value: Rc<RefCell<T>>,
}

impl<T: Clone> StateRef<T> {
    pub fn get(&self) -> T {
        self.value.borrow().clone()
    }

    pub fn set(&self, value: T) {
        *self.value.borrow_mut() = value;
    }

    pub fn update<F>(&self, f: F)
    where
        F: FnOnce(&mut T),
    {
        f(&mut self.value.borrow_mut());
    }
}

impl<T> Clone for StateRef<T> {
    fn clone(&self) -> Self {
        Self {
            value: Rc::clone(&self.value),
        }
    }
}

/// State hook for managing component state.
pub struct StateHook<T> {
    state: StateRef<T>,
}

impl<T> StateHook<T> {
    pub fn new(initial: T) -> Self {
        Self {
            state: StateRef {
                value: Rc::new(RefCell::new(initial)),
            },
        }
    }

    pub fn state(&self) -> &StateRef<T> {
        &self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_hook() {
        let hook = StateHook::new(42);
        assert_eq!(hook.state().get(), 42);

        hook.state().set(100);
        assert_eq!(hook.state().get(), 100);
    }

    #[test]
    fn test_state_update() {
        let hook = StateHook::new(0);
        hook.state().update(|v| *v += 10);
        assert_eq!(hook.state().get(), 10);
    }

    #[test]
    fn test_state_clone() {
        let hook = StateHook::new(String::from("hello"));
        let state = hook.state().clone();
        state.set(String::from("world"));
        assert_eq!(hook.state().get(), "world");
    }
}
