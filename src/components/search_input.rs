//! SearchInput component.

/// Search input component.
pub struct SearchInput {
    pub query: String,
    pub placeholder: String,
    pub is_focused: bool,
}

impl SearchInput {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            placeholder: "Search...".to_string(),
            is_focused: false,
        }
    }

    pub fn with_query(mut self, query: &str) -> Self {
        self.query = query.to_string();
        self
    }

    pub fn with_placeholder(mut self, placeholder: &str) -> Self {
        self.placeholder = placeholder.to_string();
        self
    }

    pub fn focused(mut self, focused: bool) -> Self {
        self.is_focused = focused;
        self
    }

    pub fn render(&self) -> String {
        let value = if self.query.is_empty() {
            self.placeholder.as_str()
        } else {
            self.query.as_str()
        };
        if self.is_focused {
            format!("\x1b[7m[{}]\x1b[0m", value)
        } else {
            format!("[{}]", value)
        }
    }
}

impl Default for SearchInput {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::reconciler::paint::Paint for SearchInput {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let border_fg = if self.is_focused {
            crate::core::types::parse_color(Some("cyan".to_string()))
        } else {
            crate::core::types::parse_color(Some("gray".to_string()))
        };
        let style = if self.is_focused {
            crate::core::types::BorderStyle::Round
        } else {
            crate::core::types::BorderStyle::Single
        };
        crate::reconciler::renderer::paint_box_full(
            buffer,
            x,
            y,
            width,
            1,
            Some(style),
            border_fg,
            crate::core::types::DEFAULT_COLOR,
            None,
            clip,
            &crate::reconciler::renderer::BorderSideFlags::all(),
            &crate::reconciler::renderer::BorderDimFlags::none(),
            false,
            None,
            crate::core::types::DEFAULT_COLOR,
        );

        let inner_x = x + 1;
        let inner_w = width.saturating_sub(2);
        let search_icon = "\u{1F50D} ";
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            inner_x,
            y,
            inner_w,
            search_icon,
            crate::core::types::parse_color(Some("gray".to_string())),
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        let icon_w = search_icon.len();
        let text_w = inner_w.saturating_sub(icon_w);
        let display = if self.query.is_empty() {
            self.placeholder.clone()
        } else {
            self.query.clone()
        };
        let fg = if self.query.is_empty() {
            crate::core::types::parse_color(Some("gray".to_string()))
        } else {
            crate::core::types::DEFAULT_COLOR
        };
        let attrs = if self.is_focused {
            crate::core::types::Attr::BOLD
        } else {
            crate::core::types::Attr::NONE
        };
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            inner_x + icon_w,
            y,
            text_w,
            &display,
            fg,
            crate::core::types::DEFAULT_COLOR,
            attrs,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}
