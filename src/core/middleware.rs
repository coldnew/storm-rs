//! Middleware pipeline for processing render output.

/// Middleware priority levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MiddlewarePriority {
    Low = 0,
    Normal = 1,
    High = 2,
    Critical = 3,
}

/// Middleware context for processing.
pub struct MiddlewareContext<'a> {
    pub output: &'a mut String,
    pub width: usize,
    pub height: usize,
    pub frame: u64,
}

/// Result of middleware processing.
#[derive(Debug)]
pub enum MiddlewareResult {
    Continue,
    Stop,
    Error(String),
}

/// Middleware trait for intercepting and modifying render output.
pub trait Middleware: Send + Sync {
    fn name(&self) -> &str;
    fn priority(&self) -> MiddlewarePriority {
        MiddlewarePriority::Normal
    }

    fn process(&mut self, _ctx: &mut MiddlewareContext<'_>) -> MiddlewareResult {
        MiddlewareResult::Continue
    }

    fn on_error(&mut self, _error: &str) {}
}

/// Middleware pipeline that processes render output through a chain.
pub struct MiddlewarePipeline {
    middlewares: Vec<Box<dyn Middleware>>,
    enabled: bool,
}

impl MiddlewarePipeline {
    pub fn new() -> Self {
        Self {
            middlewares: Vec::new(),
            enabled: true,
        }
    }

    pub fn add<M: Middleware + 'static>(&mut self, middleware: M) {
        self.middlewares.push(Box::new(middleware));
        self.middlewares
            .sort_by_key(|m| std::cmp::Reverse(m.priority()));
    }

    pub fn remove(&mut self, name: &str) {
        self.middlewares.retain(|m| m.name() != name);
    }

    pub fn enable(&mut self) {
        self.enabled = true;
    }

    pub fn disable(&mut self) {
        self.enabled = false;
    }

    /// Process output through all middlewares.
    pub fn process(
        &mut self,
        output: &mut String,
        width: usize,
        height: usize,
        frame: u64,
    ) -> Result<(), String> {
        if !self.enabled {
            return Ok(());
        }

        let mut ctx = MiddlewareContext {
            output,
            width,
            height,
            frame,
        };

        for middleware in &mut self.middlewares {
            match middleware.process(&mut ctx) {
                MiddlewareResult::Continue => continue,
                MiddlewareResult::Stop => break,
                MiddlewareResult::Error(e) => {
                    middleware.on_error(&e);
                    return Err(e);
                }
            }
        }

        Ok(())
    }

    pub fn middleware_count(&self) -> usize {
        self.middlewares.len()
    }

    pub fn clear(&mut self) {
        self.middlewares.clear();
    }
}

impl Default for MiddlewarePipeline {
    fn default() -> Self {
        Self::new()
    }
}

/// Built-in middleware: strips ANSI codes.
pub struct AnsiStripMiddleware {
    enabled: bool,
}

impl AnsiStripMiddleware {
    pub fn new() -> Self {
        Self { enabled: true }
    }
}

impl Default for AnsiStripMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl Middleware for AnsiStripMiddleware {
    fn name(&self) -> &str {
        "ansi-strip"
    }
    fn priority(&self) -> MiddlewarePriority {
        MiddlewarePriority::Low
    }

    fn process(&mut self, ctx: &mut MiddlewareContext<'_>) -> MiddlewareResult {
        if !self.enabled {
            return MiddlewareResult::Continue;
        }

        let mut stripped = String::new();
        let mut in_escape = false;

        for ch in ctx.output.chars() {
            if ch == '\x1b' {
                in_escape = true;
                continue;
            }
            if in_escape {
                if ch == 'm'
                    || ch == 'H'
                    || ch == 'J'
                    || ch == 'K'
                    || ch == 'A'
                    || ch == 'B'
                    || ch == 'C'
                    || ch == 'D'
                    || ch == 'S'
                    || ch == 'T'
                    || ch == 'r'
                {
                    in_escape = false;
                }
                continue;
            }
            stripped.push(ch);
        }

        *ctx.output = stripped;
        MiddlewareResult::Continue
    }
}

/// Built-in middleware: limits output size.
pub struct OutputLimitMiddleware {
    pub max_bytes: usize,
}

impl OutputLimitMiddleware {
    pub fn new(max_bytes: usize) -> Self {
        Self { max_bytes }
    }
}

impl Middleware for OutputLimitMiddleware {
    fn name(&self) -> &str {
        "output-limit"
    }
    fn priority(&self) -> MiddlewarePriority {
        MiddlewarePriority::High
    }

    fn process(&mut self, ctx: &mut MiddlewareContext<'_>) -> MiddlewareResult {
        let bytes = ctx.output.len();
        if bytes > self.max_bytes {
            ctx.output.truncate(self.max_bytes);
        }
        MiddlewareResult::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_middleware_pipeline() {
        let mut pipeline = MiddlewarePipeline::new();
        pipeline.add(AnsiStripMiddleware::new());
        assert_eq!(pipeline.middleware_count(), 1);
    }

    #[test]
    fn test_ansi_strip() {
        let mut pipeline = MiddlewarePipeline::new();
        pipeline.add(AnsiStripMiddleware::new());

        let mut output = "\x1b[31mHello\x1b[0m".to_string();
        pipeline.process(&mut output, 80, 24, 0).unwrap();
        assert_eq!(output, "Hello");
    }

    #[test]
    fn test_output_limit() {
        let mut pipeline = MiddlewarePipeline::new();
        pipeline.add(OutputLimitMiddleware::new(5));

        let mut output = "Hello, World!".to_string();
        pipeline.process(&mut output, 80, 24, 0).unwrap();
        assert_eq!(output, "Hello");
    }

    #[test]
    fn test_middleware_priority_ordering() {
        let mut pipeline = MiddlewarePipeline::new();
        pipeline.add(AnsiStripMiddleware::new()); // Low
        pipeline.add(OutputLimitMiddleware::new(1000)); // High

        // Process triggers sorting
        let mut output = "test".to_string();
        pipeline.process(&mut output, 80, 24, 0).unwrap();

        // After sorting, high priority middleware should come first
        assert_eq!(pipeline.middlewares[0].name(), "output-limit");
        assert_eq!(pipeline.middlewares[1].name(), "ansi-strip");
    }
}
