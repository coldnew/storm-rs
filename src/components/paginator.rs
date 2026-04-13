//! Paginator component.

/// Pagination component.
pub struct Paginator {
    pub current_page: usize,
    pub total_pages: usize,
}

impl Paginator {
    pub fn new(total_pages: usize) -> Self {
        Self {
            current_page: 1,
            total_pages: total_pages.max(1),
        }
    }

    pub fn current_page(mut self, page: usize) -> Self {
        self.current_page = page.clamp(1, self.total_pages);
        self
    }

    pub fn render(&self) -> String {
        format!(
            "< Prev | Page {}/{} | Next >",
            self.current_page, self.total_pages
        )
    }
}

impl crate::reconciler::paint::Paint for Paginator {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let text = format!(
            "< Prev | Page {}/{} | Next >",
            self.current_page, self.total_pages
        );
        let fg = crate::core::types::DEFAULT_COLOR;
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y,
            width,
            &text,
            fg,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        let prev_start = 0usize;
        let next_label = "Next >";
        let next_start = text.len() - next_label.len();
        let page_label = format!("Page {}/{}", self.current_page, self.total_pages);
        let page_start = text.find(&page_label).unwrap_or(0);
        if x + prev_start < clip.x2 && y < clip.y2 {
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x + prev_start,
                y,
                6,
                "< Prev",
                crate::core::types::parse_color(Some("cyan".to_string())),
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::BOLD,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
        }
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x + page_start,
            y,
            page_label.len(),
            &page_label,
            fg,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
        if x + next_start < clip.x2 && y < clip.y2 {
            crate::reconciler::renderer::paint_text_with_bg(
                buffer,
                x + next_start,
                y,
                next_label.len(),
                next_label,
                crate::core::types::parse_color(Some("cyan".to_string())),
                crate::core::types::DEFAULT_COLOR,
                crate::core::types::Attr::BOLD,
                crate::core::types::DEFAULT_COLOR,
                clip,
            );
        }
    }

    fn natural_height(&self, _width: usize) -> usize {
        1
    }
}
