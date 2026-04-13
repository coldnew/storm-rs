//! Cell edit state and handler for inline cell editing in tables/data grids.

use crate::input::types::KeyEvent;

/// State for an inline cell edit operation.
#[derive(Debug, Clone)]
pub struct CellEditState {
    pub row: usize,
    pub col: usize,
    pub value: String,
    pub cursor: usize,
}

/// Result of cell edit handling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellEditAction {
    /// Editing continues — a re-render is needed.
    Updated,
    /// User committed the edit (Enter).
    Committed,
    /// User cancelled the edit (Escape).
    Cancelled,
    /// The event was not handled.
    NotHandled,
}

/// Process a key event while in inline cell editing mode.
///
/// Mutates `edit_state` in place and returns the action taken.
pub fn handle_cell_edit(edit_state: &mut CellEditState, event: &KeyEvent) -> CellEditAction {
    if event.name == crate::input::types::KeyName::Escape {
        return CellEditAction::Cancelled;
    }
    if event.name == crate::input::types::KeyName::Enter {
        return CellEditAction::Committed;
    }
    if event.name == crate::input::types::KeyName::Backspace {
        if edit_state.cursor > 0 {
            edit_state.value = edit_state.value[..edit_state.cursor - 1].to_string()
                + &edit_state.value[edit_state.cursor..];
            edit_state.cursor -= 1;
        }
        return CellEditAction::Updated;
    }
    if event.name == crate::input::types::KeyName::Delete {
        if edit_state.cursor < edit_state.value.len() {
            edit_state.value = edit_state.value[..edit_state.cursor].to_string()
                + &edit_state.value[edit_state.cursor + 1..];
        }
        return CellEditAction::Updated;
    }
    if event.name == crate::input::types::KeyName::Left {
        if edit_state.cursor > 0 {
            edit_state.cursor -= 1;
        }
        return CellEditAction::Updated;
    }
    if event.name == crate::input::types::KeyName::Right {
        if edit_state.cursor < edit_state.value.len() {
            edit_state.cursor += 1;
        }
        return CellEditAction::Updated;
    }
    if event.name == crate::input::types::KeyName::Home {
        edit_state.cursor = 0;
        return CellEditAction::Updated;
    }
    if event.name == crate::input::types::KeyName::End {
        edit_state.cursor = edit_state.value.len();
        return CellEditAction::Updated;
    }
    if let Some(ch) = event.char {
        if ch.len_utf8() == 1 && !event.ctrl && !event.meta {
            edit_state.value.insert(edit_state.cursor, ch);
            edit_state.cursor += 1;
            return CellEditAction::Updated;
        }
    }
    CellEditAction::NotHandled
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::types::KeyName;

    fn make_key(name: KeyName, ch: Option<char>, ctrl: bool) -> KeyEvent {
        KeyEvent {
            name,
            char: ch,
            code: None,
            ctrl,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        }
    }

    #[test]
    fn test_cell_edit_escape() {
        let mut state = CellEditState {
            row: 0,
            col: 0,
            value: "abc".to_string(),
            cursor: 1,
        };
        let result = handle_cell_edit(&mut state, &make_key(KeyName::Escape, None, false));
        assert_eq!(result, CellEditAction::Cancelled);
    }

    #[test]
    fn test_cell_edit_enter() {
        let mut state = CellEditState {
            row: 0,
            col: 0,
            value: "abc".to_string(),
            cursor: 1,
        };
        let result = handle_cell_edit(&mut state, &make_key(KeyName::Enter, None, false));
        assert_eq!(result, CellEditAction::Committed);
    }

    #[test]
    fn test_cell_edit_char_input() {
        let mut state = CellEditState {
            row: 0,
            col: 0,
            value: "ac".to_string(),
            cursor: 1,
        };
        let result = handle_cell_edit(&mut state, &make_key(KeyName::Char('b'), Some('b'), false));
        assert_eq!(result, CellEditAction::Updated);
        assert_eq!(state.value, "abc");
        assert_eq!(state.cursor, 2);
    }

    #[test]
    fn test_cell_edit_backspace() {
        let mut state = CellEditState {
            row: 0,
            col: 0,
            value: "abc".to_string(),
            cursor: 2,
        };
        handle_cell_edit(&mut state, &make_key(KeyName::Backspace, None, false));
        assert_eq!(state.value, "ac");
        assert_eq!(state.cursor, 1);
    }
}
