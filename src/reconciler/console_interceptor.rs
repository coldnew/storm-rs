//! Console interceptor — intercepts stdout/stderr for in-app display.
//!
//! Adapted from TS `console-interceptor.ts`: monkey-patches console.log/warn/error
//! so they don't corrupt the alt-screen buffer. Restores originals on dispose.

use std::io::Write;

/// Options for the console interceptor.
#[derive(Debug, Clone)]
pub struct ConsoleInterceptorOptions {
    /// When true, console.log/warn/error write through the TUI screen.
    pub patch_console: bool,
}

impl Default for ConsoleInterceptorOptions {
    fn default() -> Self {
        Self {
            patch_console: false,
        }
    }
}

/// Intercepts console output to prevent corruption of the TUI display.
///
/// In alt-screen mode, direct writes to stdout/stderr corrupt the display.
/// This interceptor captures console output and either suppresses it
/// or redirects it through the TUI screen buffer.
pub struct ConsoleInterceptor {
    patch_console: bool,
    suppressed_warnings: Vec<String>,
    is_active: bool,
}

impl ConsoleInterceptor {
    /// Create a new console interceptor.
    pub fn new(patch_console: bool) -> Self {
        Self {
            patch_console,
            suppressed_warnings: Vec::new(),
            is_active: true,
        }
    }

    /// Create with options.
    pub fn with_options(options: ConsoleInterceptorOptions) -> Self {
        Self::new(options.patch_console)
    }

    /// Intercept a log message.
    /// Returns the message if it should be written through the TUI,
    /// or None if it should be suppressed.
    pub fn intercept_log(&mut self, args: &[&str]) -> Option<String> {
        if !self.is_active {
            return Some(args.join(" "));
        }

        if self.patch_console {
            let msg = args.join(" ");
            Some(msg)
        } else {
            None
        }
    }

    /// Intercept a warning message.
    /// Warnings are always suppressed in alt-screen mode to prevent
    /// React dev warnings from corrupting the TUI display.
    pub fn intercept_warn(&mut self, args: &[&str]) -> Option<String> {
        if !self.is_active {
            return Some(args.join(" "));
        }

        self.suppressed_warnings.push(args.join(" "));

        if self.patch_console {
            let msg = args.join(" ");
            Some(msg)
        } else {
            None
        }
    }

    /// Intercept an error message.
    /// Like warnings, errors are suppressed in alt-screen mode.
    pub fn intercept_error(&mut self, args: &[&str]) -> Option<String> {
        if !self.is_active {
            return Some(args.join(" "));
        }

        self.suppressed_warnings.push(args.join(" "));

        if self.patch_console {
            let msg = args.join(" ");
            Some(msg)
        } else {
            None
        }
    }

    /// Write a message through the TUI screen.
    /// This is used when `patch_console` is true.
    pub fn write_through(&self, msg: &str) {
        let mut stdout = std::io::stdout();
        let _ = write!(stdout, "{}\n", msg);
        let _ = stdout.flush();
    }

    /// Get the count of suppressed warnings.
    pub fn suppressed_warning_count(&self) -> usize {
        self.suppressed_warnings.len()
    }

    /// Get a reference to the suppressed warnings.
    pub fn suppressed_warnings(&self) -> &[String] {
        &self.suppressed_warnings
    }

    /// Check if patching is enabled.
    pub fn is_patch_console(&self) -> bool {
        self.patch_console
    }

    /// Check if the interceptor is active.
    pub fn is_active(&self) -> bool {
        self.is_active
    }

    /// Restore original console behavior.
    /// Prints a summary of suppressed warnings if any exist.
    pub fn restore(&mut self) {
        if !self.is_active {
            return;
        }
        self.is_active = false;

        if !self.suppressed_warnings.is_empty() {
            eprintln!(
                "[storm] {} console warnings were suppressed during TUI session.",
                self.suppressed_warnings.len()
            );
        }
    }
}

impl Drop for ConsoleInterceptor {
    fn drop(&mut self) {
        self.restore();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_intercept_log_unpatched() {
        let mut interceptor = ConsoleInterceptor::new(false);
        let result = interceptor.intercept_log(&["Hello", "world"]);
        assert!(result.is_none());
    }

    #[test]
    fn test_intercept_log_patched() {
        let mut interceptor = ConsoleInterceptor::new(true);
        let result = interceptor.intercept_log(&["Hello", "world"]);
        assert_eq!(result, Some("Hello world".to_string()));
    }

    #[test]
    fn test_intercept_warn_suppressed() {
        let mut interceptor = ConsoleInterceptor::new(false);
        let result = interceptor.intercept_warn(&["Warning!"]);
        assert!(result.is_none());
        assert_eq!(interceptor.suppressed_warning_count(), 1);
    }

    #[test]
    fn test_intercept_warn_patched() {
        let mut interceptor = ConsoleInterceptor::new(true);
        let result = interceptor.intercept_warn(&["Warning!"]);
        assert_eq!(result, Some("Warning!".to_string()));
        assert_eq!(interceptor.suppressed_warning_count(), 1);
    }

    #[test]
    fn test_intercept_error_suppressed() {
        let mut interceptor = ConsoleInterceptor::new(false);
        let result = interceptor.intercept_error(&["Error!"]);
        assert!(result.is_none());
        assert_eq!(interceptor.suppressed_warning_count(), 1);
    }

    #[test]
    fn test_restore() {
        let mut interceptor = ConsoleInterceptor::new(false);
        interceptor.intercept_warn(&["test"]);
        assert!(interceptor.is_active());
        interceptor.restore();
        assert!(!interceptor.is_active());
    }

    #[test]
    fn test_intercept_when_inactive() {
        let mut interceptor = ConsoleInterceptor::new(false);
        interceptor.restore();
        let result = interceptor.intercept_log(&["Hello"]);
        assert_eq!(result, Some("Hello".to_string()));
    }

    #[test]
    fn test_with_options() {
        let interceptor = ConsoleInterceptor::with_options(ConsoleInterceptorOptions {
            patch_console: true,
        });
        assert!(interceptor.is_patch_console());
    }
}
