//! TabbedContent component.

use super::tabs::Tabs;

/// Tabbed content container.
pub struct TabbedContent {
    pub tabs: Vec<String>,
    pub panels: Vec<String>,
    pub active: usize,
}

impl TabbedContent {
    pub fn new(tabs: Vec<String>, panels: Vec<String>) -> Self {
        Self {
            tabs,
            panels,
            active: 0,
        }
    }

    pub fn active(mut self, index: usize) -> Self {
        if index < self.tabs.len() {
            self.active = index;
        }
        self
    }

    pub fn render(&self) -> String {
        let tab_bar = Tabs::new(self.tabs.clone())
            .with_active(self.active)
            .render();
        let panel = self.panels.get(self.active).cloned().unwrap_or_default();
        format!("{}\n{}", tab_bar, panel)
    }
}

impl crate::reconciler::paint::Paint for TabbedContent {
    fn paint(
        &self,
        buffer: &mut crate::core::buffer::ScreenBuffer,
        x: usize,
        y: usize,
        width: usize,
        clip: &crate::reconciler::renderer::ClipRect,
    ) {
        let tabs = Tabs::new(self.tabs.clone()).with_active(self.active);
        crate::reconciler::paint::Paint::paint(&tabs, buffer, x, y, width, clip);
        let panel = self.panels.get(self.active).cloned().unwrap_or_default();
        crate::reconciler::renderer::paint_text_with_bg(
            buffer,
            x,
            y + 1,
            width,
            &panel,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::DEFAULT_COLOR,
            crate::core::types::Attr::NONE,
            crate::core::types::DEFAULT_COLOR,
            clip,
        );
    }

    fn natural_height(&self, _width: usize) -> usize {
        2
    }
}
