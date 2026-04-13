//! Screen abstraction that manages the terminal display.

use crate::core::ansi::{CLEAR_SCREEN, CURSOR_SHOW};
use crate::core::buffer::ScreenBuffer;
use crate::core::diff::{DiffRenderer, DiffResult, LinkRange};
use crate::core::render_context::RenderContext;
use crossterm::cursor::{Hide, Show};
use crossterm::execute;
use crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen};
use std::io::{self, Write};

/// Screen configuration options.
#[derive(Debug, Clone)]
pub struct ScreenOptions {
    pub width: usize,
    pub height: usize,
    pub alt_screen: bool,
    pub cursor_visible: bool,
    pub mouse_enabled: bool,
    pub sync_updates: bool,
}

impl Default for ScreenOptions {
    fn default() -> Self {
        Self {
            width: 80,
            height: 24,
            alt_screen: true,
            cursor_visible: false,
            mouse_enabled: false,
            sync_updates: true,
        }
    }
}

/// Main screen that manages terminal output.
pub struct Screen {
    buffer: ScreenBuffer,
    diff_renderer: DiffRenderer,
    render_context: RenderContext,
    options: ScreenOptions,
    is_active: bool,
    frame_count: u64,
}

impl Screen {
    pub fn new(options: ScreenOptions) -> Self {
        let buffer = ScreenBuffer::new(options.width, options.height);
        let diff_renderer = DiffRenderer::new(options.width, options.height);
        let render_context = RenderContext::new(options.width, options.height);

        Self {
            buffer,
            diff_renderer,
            render_context,
            options,
            is_active: false,
            frame_count: 0,
        }
    }

    pub fn buffer(&self) -> &ScreenBuffer {
        &self.buffer
    }

    pub fn buffer_mut(&mut self) -> &mut ScreenBuffer {
        &mut self.buffer
    }

    pub fn set_buffer(&mut self, buffer: ScreenBuffer) {
        self.buffer = buffer;
    }

    pub fn width(&self) -> usize {
        self.options.width
    }

    pub fn height(&self) -> usize {
        self.options.height
    }

    /// Activate the screen (enter alternate screen, hide cursor, etc.).
    pub fn activate(&mut self) -> io::Result<()> {
        if self.is_active {
            return Ok(());
        }

        let stdout = io::stdout();
        let mut handle = stdout.lock();

        if self.options.alt_screen {
            execute!(handle, EnterAlternateScreen)?;
        }
        if !self.options.cursor_visible {
            execute!(handle, Hide)?;
        }

        write!(handle, "{}", CLEAR_SCREEN)?;
        handle.flush()?;

        self.is_active = true;
        Ok(())
    }

    /// Deactivate the screen (leave alternate screen, show cursor, etc.).
    pub fn deactivate(&mut self) -> io::Result<()> {
        if !self.is_active {
            return Ok(());
        }

        let stdout = io::stdout();
        let mut handle = stdout.lock();

        if self.options.cursor_visible {
            execute!(handle, Show)?;
        } else {
            write!(handle, "{}", CURSOR_SHOW)?;
        }

        if self.options.alt_screen {
            execute!(handle, LeaveAlternateScreen)?;
        }

        handle.flush()?;
        self.is_active = false;
        Ok(())
    }

    /// Render the current buffer to the terminal.
    pub fn render(&mut self, links: &[LinkRange]) -> io::Result<DiffResult> {
        self.frame_count += 1;
        self.render_context.advance_frame();

        let result = self
            .diff_renderer
            .render(&self.buffer, links, Some(&self.render_context));

        if !result.output.is_empty() {
            let stdout = io::stdout();
            let mut handle = stdout.lock();
            write!(handle, "{}", result.output)?;
            handle.flush()?;
        }

        self.buffer.reset_paint_tracking();
        Ok(result)
    }

    /// Resize the screen.
    pub fn resize(&mut self, width: usize, height: usize) -> io::Result<()> {
        self.options.width = width;
        self.options.height = height;
        self.buffer.resize(width, height);
        self.diff_renderer.resize(width, height);
        self.render_context.resize(width, height);
        Ok(())
    }

    /// Clear the screen.
    pub fn clear(&mut self) {
        self.buffer.clear();
    }

    /// Set cursor visibility.
    pub fn set_cursor_visible(&mut self, visible: bool) {
        self.options.cursor_visible = visible;
        self.diff_renderer.set_cursor_visible(visible);
    }

    /// Enable or disable mouse input.
    pub fn set_mouse_enabled(&mut self, enabled: bool) {
        self.options.mouse_enabled = enabled;
    }

    /// Check if the screen is active.
    pub fn is_active(&self) -> bool {
        self.is_active
    }

    /// Get the frame count.
    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    /// Get the render context.
    pub fn render_context(&self) -> &RenderContext {
        &self.render_context
    }

    /// Get mutable render context.
    pub fn render_context_mut(&mut self) -> &mut RenderContext {
        &mut self.render_context
    }

    /// Invalidate the diff cache.
    pub fn invalidate(&mut self) {
        self.diff_renderer.invalidate();
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = self.deactivate();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_screen_creation() {
        let screen = Screen::new(ScreenOptions {
            width: 100,
            height: 30,
            ..Default::default()
        });
        assert_eq!(screen.width(), 100);
        assert_eq!(screen.height(), 30);
        assert!(!screen.is_active());
    }

    #[test]
    fn test_screen_clear() {
        let mut screen = Screen::new(ScreenOptions::default());
        screen.clear();
    }

    #[test]
    fn test_screen_resize() {
        let mut screen = Screen::new(ScreenOptions::default());
        screen.resize(120, 40).unwrap();
        assert_eq!(screen.width(), 120);
        assert_eq!(screen.height(), 40);
    }

    #[test]
    fn test_screen_cursor_visibility() {
        let mut screen = Screen::new(ScreenOptions::default());
        screen.set_cursor_visible(true);
        assert!(screen.options.cursor_visible);
    }
}
