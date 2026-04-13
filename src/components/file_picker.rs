//! FilePicker component.

use std::collections::HashSet;

/// File picker component.
pub struct FilePicker {
    pub files: Vec<String>,
    pub selected: usize,
    pub filter_query: Option<String>,
    pub multi_select: bool,
    pub selected_files: HashSet<String>,
}

impl FilePicker {
    pub fn new(files: Vec<String>) -> Self {
        Self {
            files,
            selected: 0,
            filter_query: None,
            multi_select: false,
            selected_files: HashSet::new(),
        }
    }

    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected.min(self.files.len().saturating_sub(1));
        self
    }

    pub fn with_filter(mut self, query: &str) -> Self {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            self.filter_query = None;
        } else {
            self.filter_query = Some(trimmed.to_lowercase());
        }
        self
    }

    pub fn multi_select(mut self, enabled: bool) -> Self {
        self.multi_select = enabled;
        self
    }

    pub fn toggle_selected_file(mut self, file: &str) -> Self {
        if self.selected_files.contains(file) {
            self.selected_files.remove(file);
        } else {
            self.selected_files.insert(file.to_string());
        }
        self
    }

    pub fn select_files(mut self, files: &[&str]) -> Self {
        for file in files {
            self.selected_files.insert((*file).to_string());
        }
        self
    }

    fn visible_files(&self) -> Vec<String> {
        match &self.filter_query {
            Some(query) => self
                .files
                .iter()
                .filter(|f| f.to_lowercase().contains(query))
                .cloned()
                .collect(),
            None => self.files.clone(),
        }
    }

    pub fn render(&self) -> String {
        let visible = self.visible_files();
        visible
            .iter()
            .enumerate()
            .map(|(i, file)| {
                let cursor = if i == self.selected { ">" } else { " " };
                if self.multi_select {
                    let marker = if self.selected_files.contains(file) {
                        "[x]"
                    } else {
                        "[ ]"
                    };
                    format!("{} {} {}", cursor, marker, file)
                } else {
                    format!("{}   {}", cursor, file)
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl crate::reconciler::paint::Paint for FilePicker {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let visible = self.visible_files();
        for (i, file) in visible.iter().enumerate() {
            let cy = y + i;
            if cy >= clip.y2 {
                break;
            }
            let is_cursor = i == self.selected;
            let fg = if is_cursor {
                crate::core::types::parse_color(Some("cyan".to_string()))
            } else {
                crate::core::types::DEFAULT_COLOR
            };
            let attrs = if is_cursor {
                crate::core::types::Attr::BOLD
            } else {
                crate::core::types::Attr::NONE
            };
            let cursor_ch = if is_cursor { "\u{25B6}" } else { " " };
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x,
                cy,
                2,
                cursor_ch,
                fg,
                crate::core::types::DEFAULT_COLOR,
                attrs,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
            let file_x = if self.multi_select {
                let is_selected = self.selected_files.contains(file);
                let marker = if is_selected { "\u{2611}" } else { "\u{2610}" };
                let marker_fg = if is_selected {
                    crate::core::types::parse_color(Some("green".to_string()))
                } else {
                    crate::core::types::DEFAULT_COLOR
                };
                crate::reconciler::renderer::paint_text_with_bg(
                    buffer,
                    x + 2,
                    cy,
                    3,
                    marker,
                    marker_fg,
                    crate::core::types::DEFAULT_COLOR,
                    crate::core::types::Attr::NONE,
                    crate::core::types::DEFAULT_COLOR,
                    clip,
                );
                x + 6
            } else {
                x + 4
            };
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                file_x,
                cy,
                width.saturating_sub(file_x - x),
                file,
                fg,
                crate::core::types::DEFAULT_COLOR,
                attrs,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        self.visible_files().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_picker_filter() {
        let picker = FilePicker::new(vec![
            "src/main.rs".to_string(),
            "src/lib.rs".to_string(),
            "README.md".to_string(),
        ])
        .with_filter("src/");

        let out = picker.render();
        assert!(out.contains("src/main.rs"));
        assert!(!out.contains("README.md"));
    }

    #[test]
    fn test_file_picker_multi_select() {
        let picker = FilePicker::new(vec!["a.rs".to_string(), "b.rs".to_string()])
            .multi_select(true)
            .select_files(&["a.rs"]);
        let out = picker.render();
        assert!(out.contains("[x] a.rs"));
        assert!(out.contains("[ ] b.rs"));
    }
}
