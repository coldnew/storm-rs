//! Chat input behavior — multi-line text input with history and wrapping.

use crate::input::types::{KeyEvent, KeyName};

/// Chat input behavior state and handler.
pub struct ChatInputBehavior {
    pub value: String,
    pub cursor: usize,
    pub max_rows: usize,
    pub max_length: Option<usize>,
    pub multiline: bool,
    pub disabled: bool,
    pub is_focused: bool,
    pub width: usize,
    pub scroll_top: usize,
    history: Vec<String>,
    history_index: isize,
    history_draft: String,
    undo_stack: Vec<(String, usize)>,
    redo_stack: Vec<(String, usize)>,
    selection_start: Option<usize>,
    selection_end: Option<usize>,
}

impl ChatInputBehavior {
    pub fn new() -> Self {
        Self {
            value: String::new(),
            cursor: 0,
            max_rows: 4,
            max_length: None,
            multiline: false,
            disabled: false,
            is_focused: true,
            width: 40,
            scroll_top: 0,
            history: Vec::new(),
            history_index: -1,
            history_draft: String::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            selection_start: None,
            selection_end: None,
        }
    }

    pub fn with_value(mut self, value: String) -> Self {
        self.cursor = value.len();
        self.value = value;
        self
    }

    pub fn with_max_rows(mut self, max_rows: usize) -> Self {
        self.max_rows = max_rows;
        self
    }

    pub fn with_max_length(mut self, max_length: usize) -> Self {
        self.max_length = Some(max_length);
        self
    }

    pub fn with_multiline(mut self, multiline: bool) -> Self {
        self.multiline = multiline;
        self
    }

    pub fn with_width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }

    pub fn set_history(&mut self, history: Vec<String>) {
        self.history = history;
    }

    pub fn has_selection(&self) -> bool {
        match (self.selection_start, self.selection_end) {
            (Some(s), Some(e)) => s != e,
            _ => false,
        }
    }

    pub fn selection_range(&self) -> Option<(usize, usize)> {
        match (self.selection_start, self.selection_end) {
            (Some(s), Some(e)) if s != e => Some((s.min(e), s.max(e))),
            _ => None,
        }
    }

    pub fn clear_selection(&mut self) {
        self.selection_start = None;
        self.selection_end = None;
    }

    fn delete_selection(&mut self) {
        if let Some((start, end)) = self.selection_range() {
            self.push_undo();
            self.value = format!("{}{}", &self.value[..start], &self.value[end..]);
            self.cursor = start;
            self.clear_selection();
        }
    }

    fn push_undo(&mut self) {
        self.undo_stack.push((self.value.clone(), self.cursor));
        if self.undo_stack.len() > 100 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    fn commit(&mut self, val: &str, cursor: usize) {
        self.value = val.to_string();
        self.cursor = cursor;
    }

    fn clamp_cursor(&mut self) {
        if self.cursor > self.value.len() {
            self.cursor = self.value.len();
        }
    }

    pub fn display_rows(&self) -> Vec<String> {
        wrap_text(&self.value, self.width)
    }

    pub fn visible_height(&self) -> usize {
        self.max_rows.min(self.display_rows().len().max(1))
    }

    pub fn show_placeholder(&self) -> bool {
        self.value.is_empty()
    }

    /// Handle a keyboard event. Returns true if the event was consumed.
    pub fn handle_key(&mut self, event: &KeyEvent) -> bool {
        if self.disabled || !self.is_focused {
            return false;
        }

        self.clamp_cursor();

        if event.ctrl && event.name == KeyName::Char('a') {
            self.selection_start = Some(0);
            self.selection_end = Some(self.value.len());
            self.cursor = self.value.len();
            return true;
        }

        if (event.ctrl && event.name == KeyName::Char('y'))
            || (event.ctrl && event.shift && event.name == KeyName::Char('z'))
        {
            self.clear_selection();
            if let Some(state) = self.redo_stack.pop() {
                self.undo_stack.push((self.value.clone(), self.cursor));
                self.commit(&state.0, state.1);
            }
            return true;
        }

        if event.ctrl && event.name == KeyName::Char('z') && !event.shift {
            self.clear_selection();
            if let Some(state) = self.undo_stack.pop() {
                self.redo_stack.push((self.value.clone(), self.cursor));
                self.commit(&state.0, state.1);
            }
            return true;
        }

        if self.multiline && (event.ctrl || event.meta) && event.name == KeyName::Enter {
            self.clear_selection();
            self.cursor = 0;
            self.scroll_top = 0;
            return true;
        }

        if event.ctrl || event.meta {
            if self.has_selection()
                && (event.name == KeyName::Backspace || event.name == KeyName::Delete)
            {
                self.delete_selection();
                return true;
            }

            self.clear_selection();

            let mut cursor = self.cursor;
            let val = self.value.clone();

            match event.name {
                KeyName::Left => {
                    cursor = word_left(&val, cursor);
                }
                KeyName::Right => {
                    cursor = word_right(&val, cursor);
                }
                KeyName::Backspace => {
                    let new_cursor = word_left(&val, cursor);
                    if new_cursor < cursor {
                        self.push_undo();
                        self.value =
                            format!("{}{}", &self.value[..new_cursor], &self.value[cursor..]);
                        cursor = new_cursor;
                    }
                }
                KeyName::Delete => {
                    let end = word_right(&val, cursor);
                    if end > cursor {
                        self.push_undo();
                        self.value = format!("{}{}", &self.value[..cursor], &self.value[end..]);
                    }
                }
                _ => return true,
            }

            self.cursor = cursor;
            self.adjust_scroll();
            return true;
        }

        if event.shift
            && matches!(
                event.name,
                KeyName::Left | KeyName::Right | KeyName::Home | KeyName::End
            )
        {
            if self.selection_start.is_none() {
                self.selection_start = Some(self.cursor);
                self.selection_end = Some(self.cursor);
            }
            let mut cursor = self.cursor;
            match event.name {
                KeyName::Left => cursor = cursor.saturating_sub(1),
                KeyName::Right => cursor = (cursor + 1).min(self.value.len()),
                KeyName::Home => cursor = 0,
                KeyName::End => cursor = self.value.len(),
                _ => {}
            }
            self.cursor = cursor;
            self.selection_end = Some(cursor);
            return true;
        }

        let cursor = self.cursor;
        let val = &self.value;

        match event.name {
            KeyName::Enter => {
                if self.multiline {
                    if self.has_selection() {
                        self.delete_selection();
                    }
                    self.push_undo();
                    self.value = format!(
                        "{}{}{}",
                        &self.value[..self.cursor],
                        '\n',
                        &self.value[self.cursor..]
                    );
                    self.cursor += 1;
                } else {
                    self.clear_selection();
                    self.cursor = 0;
                    self.scroll_top = 0;
                }
            }
            KeyName::Backspace => {
                if self.has_selection() {
                    self.delete_selection();
                } else if self.cursor > 0 {
                    self.push_undo();
                    self.value = format!(
                        "{}{}",
                        &self.value[..self.cursor - 1],
                        &self.value[self.cursor..]
                    );
                    self.cursor -= 1;
                } else {
                    return true;
                }
            }
            KeyName::Delete => {
                if self.has_selection() {
                    self.delete_selection();
                } else if self.cursor < self.value.len() {
                    self.push_undo();
                    self.value = format!(
                        "{}{}",
                        &self.value[..self.cursor],
                        &self.value[self.cursor + 1..]
                    );
                } else {
                    return true;
                }
            }
            KeyName::Left => {
                self.clear_selection();
                self.cursor = self.cursor.saturating_sub(1);
            }
            KeyName::Right => {
                self.clear_selection();
                self.cursor = (self.cursor + 1).min(self.value.len());
            }
            KeyName::Home => {
                self.clear_selection();
                self.cursor = 0;
            }
            KeyName::End => {
                self.clear_selection();
                self.cursor = self.value.len();
            }
            KeyName::Up => {
                self.clear_selection();
                if let Some(prev) = self.history_prev() {
                    self.value = prev;
                    self.cursor = self.value.len();
                }
            }
            KeyName::Down => {
                self.clear_selection();
                if let Some(next) = self.history_next() {
                    self.value = next;
                    self.cursor = self.value.len();
                }
            }
            _ => {
                if let Some(ch) = event.char {
                    if ch.len_utf8() == 1 && !event.ctrl && !event.meta {
                        if self.has_selection() {
                            self.delete_selection();
                        }
                        if self.max_length.map_or(true, |ml| self.value.len() < ml) {
                            self.push_undo();
                            self.value.insert(self.cursor, ch);
                            self.cursor += 1;
                        }
                    } else {
                        return false;
                    }
                } else {
                    return false;
                }
            }
        }

        self.adjust_scroll();
        true
    }

    fn history_prev(&mut self) -> Option<String> {
        if self.history.is_empty() {
            return None;
        }
        if self.history_index == -1 && self.value.is_empty() {
            return None;
        }
        if self.history_index == -1 {
            self.history_draft = self.value.clone();
        }
        let idx = (self.history_index + 1).min(self.history.len() as isize - 1);
        self.history_index = idx;
        self.history
            .get(self.history.len() - 1 - idx as usize)
            .cloned()
    }

    fn history_next(&mut self) -> Option<String> {
        if self.history_index < 0 {
            return None;
        }
        if self.history_index > 0 {
            self.history_index -= 1;
            self.history
                .get(self.history.len() - 1 - self.history_index as usize)
                .cloned()
        } else {
            self.history_index = -1;
            Some(self.history_draft.clone())
        }
    }

    fn adjust_scroll(&mut self) {
        let rows = wrap_text(&self.value, self.width);
        let cursor_row = find_cursor_row(&self.value, &rows, self.cursor);
        if cursor_row < self.scroll_top {
            self.scroll_top = cursor_row;
        } else if cursor_row >= self.scroll_top + self.max_rows {
            self.scroll_top = cursor_row - self.max_rows + 1;
        }
    }
}

fn word_left(val: &str, cursor: usize) -> usize {
    let bytes = val.as_bytes();
    let mut c = cursor;
    while c > 0 && bytes[c - 1] == b' ' {
        c -= 1;
    }
    while c > 0 && bytes[c - 1] != b' ' {
        c -= 1;
    }
    c
}

fn word_right(val: &str, cursor: usize) -> usize {
    let bytes = val.as_bytes();
    let mut c = cursor;
    while c < val.len() && bytes[c] != b' ' {
        c += 1;
    }
    while c < val.len() && bytes[c] == b' ' {
        c += 1;
    }
    c
}

fn wrap_text(text: &str, width: usize) -> Vec<String> {
    if width == 0 || text.is_empty() {
        return vec![String::new()];
    }
    let mut rows = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            rows.push(String::new());
            continue;
        }
        let mut remaining = line;
        while !remaining.is_empty() {
            let end = remaining.len().min(width);
            rows.push(remaining[..end].to_string());
            remaining = &remaining[end..];
        }
    }
    rows
}

fn find_cursor_row(text: &str, rows: &[String], cursor: usize) -> usize {
    let mut pos = 0;
    for (i, row) in rows.iter().enumerate() {
        if cursor <= pos + row.len() {
            return i;
        }
        pos += row.len();
    }
    rows.len().saturating_sub(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_key(name: KeyName, ch: Option<char>) -> KeyEvent {
        KeyEvent {
            name,
            char: ch,
            code: None,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            sequence: String::new(),
        }
    }

    #[test]
    fn test_chat_input_char() {
        let mut ci = ChatInputBehavior::new();
        ci.handle_key(&make_key(KeyName::Char('a'), Some('a')));
        assert_eq!(ci.value, "a");
        assert_eq!(ci.cursor, 1);
    }

    #[test]
    fn test_chat_input_backspace() {
        let mut ci = ChatInputBehavior::new().with_value("abc".to_string());
        ci.cursor = 3;
        ci.handle_key(&make_key(KeyName::Backspace, None));
        assert_eq!(ci.value, "ab");
        assert_eq!(ci.cursor, 2);
    }

    #[test]
    fn test_chat_input_max_length() {
        let mut ci = ChatInputBehavior::new().with_max_length(3);
        ci.handle_key(&make_key(KeyName::Char('a'), Some('a')));
        ci.handle_key(&make_key(KeyName::Char('b'), Some('b')));
        ci.handle_key(&make_key(KeyName::Char('c'), Some('c')));
        ci.handle_key(&make_key(KeyName::Char('d'), Some('d')));
        assert_eq!(ci.value, "abc");
    }
}
