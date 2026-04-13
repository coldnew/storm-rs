//! ConfirmDialog component.

/// Confirmation dialog component.
pub struct ConfirmDialog {
    pub title: String,
    pub message: String,
    pub confirm_label: String,
    pub cancel_label: String,
    pub focused_confirm: bool,
}

impl ConfirmDialog {
    pub fn new(title: &str, message: &str) -> Self {
        Self {
            title: title.to_string(),
            message: message.to_string(),
            confirm_label: "Confirm".to_string(),
            cancel_label: "Cancel".to_string(),
            focused_confirm: true,
        }
    }

    pub fn labels(mut self, confirm: &str, cancel: &str) -> Self {
        self.confirm_label = confirm.to_string();
        self.cancel_label = cancel.to_string();
        self
    }

    pub fn focused_confirm(mut self, focused_confirm: bool) -> Self {
        self.focused_confirm = focused_confirm;
        self
    }

    pub fn render(&self) -> String {
        let confirm = if self.focused_confirm {
            format!("[{}]", self.confirm_label)
        } else {
            self.confirm_label.clone()
        };
        let cancel = if self.focused_confirm {
            self.cancel_label.clone()
        } else {
            format!("[{}]", self.cancel_label)
        };

        format!("{}\n{}\n{}  {}", self.title, self.message, confirm, cancel)
    }
}

impl crate::reconciler::paint::Paint for ConfirmDialog {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let border_color = crate::core::types::parse_color(Some("yellow".to_string()));
        crate::reconciler::renderer::paint_box_full(
            buffer,
            x,
            y,
            width,
            3,
            Some(crate::core::types::BorderStyle::Round),
            border_color,
            crate::core::types::DEFAULT_COLOR,
            Some(&self.title),
            clip,
            &crate::reconciler::renderer::BorderSideFlags::all(),
            &crate::reconciler::renderer::BorderDimFlags::none(),
            false,
            None,
            crate::core::types::DEFAULT_COLOR,
        );
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x + 2,
            y + 1,
            width.saturating_sub(4),
            &self.message,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        let confirm = if self.focused_confirm {
            format!("[{}]", self.confirm_label)
        } else {
            self.confirm_label.clone()
        };
        let cancel = if self.focused_confirm {
            self.cancel_label.clone()
        } else {
            format!("[{}]", self.cancel_label)
        };
        let options = format!("{}  {}", confirm, cancel);
        let options_fg = if self.focused_confirm {
            crate::core::types::parse_color(Some("cyan".to_string()))
        } else {
            crate::core::types::parse_color(Some("green".to_string()))
        };
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x + 2,
            y + 2,
            width.saturating_sub(4),
            &options,
            options_fg,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::BOLD,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        3
    }
}
