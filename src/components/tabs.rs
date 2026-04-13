//! Tabs component - tabbed interface.

use crate::core::buffer::ScreenBuffer;
use crate::core::types::{parse_color, Attr, DEFAULT_COLOR};
use crate::reconciler::paint::Paint;
use crate::reconciler::renderer::{paint_hline, paint_text_with_bg, ClipRect};

/// Tabs component for tabbed navigation.
pub struct Tabs {
    pub tab_names: Vec<String>,
    pub active_tab: usize,
    pub show_border: bool,
}

impl Tabs {
    pub fn new(tab_names: Vec<String>) -> Self {
        Self {
            tab_names,
            active_tab: 0,
            show_border: true,
        }
    }

    pub fn with_active(mut self, index: usize) -> Self {
        if index < self.tab_names.len() {
            self.active_tab = index;
        }
        self
    }

    pub fn with_border(mut self, show: bool) -> Self {
        self.show_border = show;
        self
    }

    pub fn activate(&mut self, index: usize) {
        if index < self.tab_names.len() {
            self.active_tab = index;
        }
    }

    pub fn activate_next(&mut self) {
        if self.active_tab < self.tab_names.len() - 1 {
            self.active_tab += 1;
        }
    }

    pub fn activate_prev(&mut self) {
        if self.active_tab > 0 {
            self.active_tab -= 1;
        }
    }

    pub fn tab_count(&self) -> usize {
        self.tab_names.len()
    }

    pub fn active_name(&self) -> Option<&str> {
        self.tab_names.get(self.active_tab).map(|s| s.as_str())
    }

    pub fn render(&self) -> String {
        let mut parts = Vec::new();
        let tabs: Vec<String> = self
            .tab_names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                if i == self.active_tab {
                    format!("\x1b[1m {} \x1b[0m", name)
                } else {
                    format!(" {} ", name)
                }
            })
            .collect();
        parts.push(tabs.join("│"));
        if self.show_border {
            let total_width =
                tabs.iter().map(|t| t.chars().count()).sum::<usize>() + (tabs.len() - 1);
            parts.push("─".repeat(total_width));
        }
        parts.join("\n")
    }
}

impl Paint for Tabs {
    fn paint(&self, buffer: &mut ScreenBuffer, x: usize, y: usize, width: usize, clip: &ClipRect) {
        let active_fg = parse_color(Some("cyan".to_string()));
        let border_fg = parse_color(Some("gray".to_string()));
        let mut cx = x;

        for (i, name) in self.tab_names.iter().enumerate() {
            if cx >= clip.x2 {
                break;
            }
            if i > 0 {
                paint_text_with_bg(
                    buffer,
                    cx,
                    y,
                    1,
                    "│",
                    border_fg,
                    DEFAULT_COLOR,
                    Attr::NONE,
                    DEFAULT_COLOR,
                    clip,
                );
                cx += 1;
            }
            let is_active = i == self.active_tab;
            let fg = if is_active { active_fg } else { DEFAULT_COLOR };
            let attrs = if is_active {
                Attr::BOLD | Attr::UNDERLINE
            } else {
                Attr::NONE
            };
            let tab_text = format!(" {} ", name);
            paint_text_with_bg(
                buffer,
                cx,
                y,
                tab_text.len(),
                &tab_text,
                fg,
                DEFAULT_COLOR,
                attrs,
                DEFAULT_COLOR,
                clip,
            );
            cx += tab_text.len();
        }

        if self.show_border && y + 1 < clip.y2 {
            paint_hline(
                buffer,
                y + 1,
                x,
                x + cx.min(width) - 1,
                '─',
                border_fg,
                DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        if self.show_border {
            2
        } else {
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tabs_basic() {
        let tabs = Tabs::new(vec![
            "Tab1".to_string(),
            "Tab2".to_string(),
            "Tab3".to_string(),
        ]);
        assert_eq!(tabs.tab_count(), 3);
        assert_eq!(tabs.active_name(), Some("Tab1"));
    }

    #[test]
    fn test_tabs_navigation() {
        let mut tabs = Tabs::new(vec!["A".to_string(), "B".to_string()]);
        tabs.activate_next();
        assert_eq!(tabs.active_name(), Some("B"));

        tabs.activate_prev();
        assert_eq!(tabs.active_name(), Some("A"));
    }

    #[test]
    fn test_tabs_render() {
        let tabs = Tabs::new(vec!["Home".to_string(), "Settings".to_string()]);
        let rendered = tabs.render();
        assert!(rendered.contains("Home"));
        assert!(rendered.contains("Settings"));
    }
}
