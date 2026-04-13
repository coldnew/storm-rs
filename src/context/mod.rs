//! TuiContext — shared context providing access to screen, input, focus, and exit.
//!
//! Since Rust doesn't have React context, this module implements a similar pattern
//! using `Rc<RefCell<>>` for shared mutable state. Components receive a
//! `Rc<RefCell<TuiContext>>` and call methods through it.

use crate::core::focus::FocusManager;
use crate::core::render_context::RenderContext;
use crate::core::screen::Screen;
use crate::input::manager::InputManager;
use std::cell::RefCell;
use std::rc::Rc;

/// Callback type for exit.
pub type ExitCallback = Rc<dyn Fn(Option<String>)>;

/// Callback type for requesting a render.
pub type RequestRenderCallback = Rc<dyn Fn()>;

/// Callback type for clearing the diff cache.
pub type ClearCallback = Rc<dyn Fn()>;

/// Callback type for committing text to scrollback.
pub type CommitTextCallback = Rc<dyn Fn(String)>;

/// Callback type for synchronous flush.
pub type FlushSyncCallback = Rc<dyn Fn(Box<dyn FnOnce()>)>;

/// Shared TUI context value — the single source of truth for a running app.
pub struct TuiContext {
    pub screen: Screen,
    pub input: InputManager,
    pub focus: FocusManager,
    pub render_context: RenderContext,
    exit: ExitCallback,
    request_render: RequestRenderCallback,
    clear: ClearCallback,
    commit_text: CommitTextCallback,
    flush_sync: FlushSyncCallback,
}

impl TuiContext {
    /// Create a new TuiContext with the given core components and callbacks.
    pub fn new(
        screen: Screen,
        input: InputManager,
        focus: FocusManager,
        render_context: RenderContext,
        exit: ExitCallback,
        request_render: RequestRenderCallback,
        clear: ClearCallback,
        commit_text: CommitTextCallback,
        flush_sync: FlushSyncCallback,
    ) -> Self {
        Self {
            screen,
            input,
            focus,
            render_context,
            exit,
            request_render,
            clear,
            commit_text,
            flush_sync,
        }
    }

    /// Exit the application with an optional error message.
    pub fn exit(&self, error: Option<String>) {
        (self.exit)(error);
    }

    /// Force a paint cycle without going through the scheduler.
    pub fn request_render(&self) {
        (self.request_render)();
    }

    /// Invalidate the diff cache and trigger a full repaint.
    pub fn clear(&self) {
        (self.clear)();
    }

    /// Write committed content above the live render area.
    pub fn commit_text(&self, text: String) {
        (self.commit_text)(text);
    }

    /// Run a callback with synchronous flushing — state updates inside commit immediately.
    pub fn flush_sync(&self, f: Box<dyn FnOnce()>) {
        (self.flush_sync)(f);
    }
}

/// Convenience alias for shared mutable TuiContext.
pub type SharedTuiContext = Rc<RefCell<TuiContext>>;

/// Builder for constructing a TuiContext with optional callbacks.
pub struct TuiContextBuilder {
    screen: Option<Screen>,
    input: Option<InputManager>,
    focus: Option<FocusManager>,
    render_context: Option<RenderContext>,
    exit: Option<ExitCallback>,
    request_render: Option<RequestRenderCallback>,
    clear: Option<ClearCallback>,
    commit_text: Option<CommitTextCallback>,
    flush_sync: Option<FlushSyncCallback>,
}

impl TuiContextBuilder {
    pub fn new() -> Self {
        Self {
            screen: None,
            input: None,
            focus: None,
            render_context: None,
            exit: None,
            request_render: None,
            clear: None,
            commit_text: None,
            flush_sync: None,
        }
    }

    pub fn screen(mut self, screen: Screen) -> Self {
        self.screen = Some(screen);
        self
    }

    pub fn input(mut self, input: InputManager) -> Self {
        self.input = Some(input);
        self
    }

    pub fn focus(mut self, focus: FocusManager) -> Self {
        self.focus = Some(focus);
        self
    }

    pub fn render_context(mut self, ctx: RenderContext) -> Self {
        self.render_context = Some(ctx);
        self
    }

    pub fn exit(mut self, cb: ExitCallback) -> Self {
        self.exit = Some(cb);
        self
    }

    pub fn request_render(mut self, cb: RequestRenderCallback) -> Self {
        self.request_render = Some(cb);
        self
    }

    pub fn clear(mut self, cb: ClearCallback) -> Self {
        self.clear = Some(cb);
        self
    }

    pub fn commit_text(mut self, cb: CommitTextCallback) -> Self {
        self.commit_text = Some(cb);
        self
    }

    pub fn flush_sync(mut self, cb: FlushSyncCallback) -> Self {
        self.flush_sync = Some(cb);
        self
    }

    pub fn build(self) -> TuiContext {
        let screen = self
            .screen
            .unwrap_or_else(|| Screen::new(crate::core::screen::ScreenOptions::default()));
        let input = self.input.unwrap_or_default();
        let focus = self.focus.unwrap_or_default();
        let render_context = self
            .render_context
            .unwrap_or_else(|| RenderContext::new(80, 24));
        let exit = self.exit.unwrap_or_else(|| Rc::new(|_| {}));
        let request_render = self.request_render.unwrap_or_else(|| Rc::new(|| {}));
        let clear = self.clear.unwrap_or_else(|| Rc::new(|| {}));
        let commit_text = self.commit_text.unwrap_or_else(|| Rc::new(|_| {}));
        let flush_sync = self.flush_sync.unwrap_or_else(|| Rc::new(|_| {}));

        TuiContext::new(
            screen,
            input,
            focus,
            render_context,
            exit,
            request_render,
            clear,
            commit_text,
            flush_sync,
        )
    }

    pub fn build_shared(self) -> SharedTuiContext {
        Rc::new(RefCell::new(self.build()))
    }
}

impl Default for TuiContextBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// TuiProvider wraps a `SharedTuiContext` so that components can access
/// screen, input, focus, exit, and request_render through a single shared reference.
///
/// Usage:
/// ```rust,ignore
/// let ctx = TuiContextBuilder::new().build_shared();
/// let provider = TuiProvider::new(ctx);
/// // Pass provider or its context to component trees
/// ```
pub struct TuiProvider {
    context: SharedTuiContext,
}

impl TuiProvider {
    pub fn new(context: SharedTuiContext) -> Self {
        Self { context }
    }

    pub fn context(&self) -> &SharedTuiContext {
        &self.context
    }

    pub fn context_cloned(&self) -> SharedTuiContext {
        Rc::clone(&self.context)
    }
}

/// Access the TuiContext from a SharedTuiContext, panicking if not available.
/// Analogous to the TS `useTui()` hook which throws if used outside a provider.
pub fn use_tui(context: &SharedTuiContext) -> std::cell::Ref<'_, TuiContext> {
    context.borrow()
}

/// Access the TuiContext mutably from a SharedTuiContext.
pub fn use_tui_mut(context: &SharedTuiContext) -> std::cell::RefMut<'_, TuiContext> {
    context.borrow_mut()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_context_builder_defaults() {
        let ctx = TuiContextBuilder::new().build();
        assert_eq!(ctx.screen.width(), 80);
        assert_eq!(ctx.screen.height(), 24);
    }

    #[test]
    fn test_context_builder_custom() {
        let screen = Screen::new(crate::core::screen::ScreenOptions {
            width: 120,
            height: 40,
            ..Default::default()
        });
        let ctx = TuiContextBuilder::new().screen(screen).build();
        assert_eq!(ctx.screen.width(), 120);
        assert_eq!(ctx.screen.height(), 40);
    }

    #[test]
    fn test_shared_context() {
        let shared = TuiContextBuilder::new().build_shared();
        {
            let ctx = shared.borrow();
            assert_eq!(ctx.screen.width(), 80);
        }
    }

    #[test]
    fn test_provider() {
        let shared = TuiContextBuilder::new().build_shared();
        let provider = TuiProvider::new(shared);
        let ctx_ref = provider.context();
        assert_eq!(ctx_ref.borrow().screen.width(), 80);
    }

    #[test]
    fn test_callbacks() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let called = Rc::new(AtomicBool::new(false));
        let called_clone = called.clone();
        let request_render: RequestRenderCallback =
            Rc::new(move || called_clone.store(true, Ordering::SeqCst));

        let ctx = TuiContextBuilder::new()
            .request_render(request_render)
            .build();
        ctx.request_render();
        assert!(called.load(Ordering::SeqCst));
    }
}
