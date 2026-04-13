//! Error boundary for catching render errors.

use std::fmt;
use thiserror::Error;

/// Render error types.
#[derive(Error, Debug)]
pub enum RenderError {
    #[error("Buffer overflow: {0}")]
    BufferOverflow(String),

    #[error("Layout error: {0}")]
    LayoutError(String),

    #[error("Style error: {0}")]
    StyleError(String),

    #[error("Unicode error: {0}")]
    UnicodeError(String),

    #[error("Terminal error: {0}")]
    TerminalError(String),

    #[error("Plugin error: {0}")]
    PluginError(String),

    #[error("Animation error: {0}")]
    AnimationError(String),

    #[error("Input error: {0}")]
    InputError(String),

    #[error("Theme error: {0}")]
    ThemeError(String),

    #[error("Unknown error: {0}")]
    Unknown(String),
}

/// Error boundary options.
#[derive(Debug, Clone)]
pub struct ErrorBoundaryOptions {
    /// Whether to catch errors and show fallback.
    pub catch_errors: bool,
    /// Whether to log errors.
    pub log_errors: bool,
    /// Maximum error count before disabling the boundary.
    pub max_errors: usize,
}

impl Default for ErrorBoundaryOptions {
    fn default() -> Self {
        Self {
            catch_errors: true,
            log_errors: true,
            max_errors: 100,
        }
    }
}

/// Error boundary that catches and handles render errors.
pub struct RenderErrorBoundary {
    error: Option<RenderError>,
    error_count: usize,
    options: ErrorBoundaryOptions,
    fallback: Option<String>,
}

impl RenderErrorBoundary {
    pub fn new() -> Self {
        Self {
            error: None,
            error_count: 0,
            options: ErrorBoundaryOptions::default(),
            fallback: None,
        }
    }

    pub fn with_options(options: ErrorBoundaryOptions) -> Self {
        Self {
            error: None,
            error_count: 0,
            options,
            fallback: None,
        }
    }

    pub fn with_fallback(mut self, fallback: String) -> Self {
        self.fallback = Some(fallback);
        self
    }

    /// Execute a fallible render operation within the boundary.
    pub fn execute<F, T>(&mut self, f: F) -> Result<T, &RenderError>
    where
        F: FnOnce() -> Result<T, RenderError>,
    {
        match f() {
            Ok(value) => Ok(value),
            Err(e) => {
                self.error_count += 1;
                if self.options.log_errors {
                    tracing::error!("RenderErrorBoundary caught: {}", e);
                }
                if self.options.catch_errors {
                    self.error = Some(e);
                    if self.error_count >= self.options.max_errors {
                        tracing::warn!(
                            "RenderErrorBoundary reached max error count ({})",
                            self.options.max_errors
                        );
                    }
                    Err(self.error.as_ref().unwrap())
                } else {
                    Err(self.error.insert(e))
                }
            }
        }
    }

    /// Check if there is a current error.
    pub fn has_error(&self) -> bool {
        self.error.is_some()
    }

    /// Get the current error.
    pub fn error(&self) -> Option<&RenderError> {
        self.error.as_ref()
    }

    /// Get the fallback string if there is an error.
    pub fn get_fallback(&self) -> Option<&str> {
        if self.error.is_some() {
            self.fallback.as_deref().or(Some("Render error occurred"))
        } else {
            None
        }
    }

    /// Reset the error state.
    pub fn reset(&mut self) {
        self.error = None;
        self.error_count = 0;
    }

    /// Get error count.
    pub fn error_count(&self) -> usize {
        self.error_count
    }

    /// Check if the boundary is disabled (max errors reached).
    pub fn is_disabled(&self) -> bool {
        self.error_count >= self.options.max_errors
    }
}

impl Default for RenderErrorBoundary {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for RenderErrorBoundary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(ref err) = self.error {
            write!(
                f,
                "ErrorBoundary[error={}, count={}]",
                err, self.error_count
            )
        } else {
            write!(f, "ErrorBoundary[ok]")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_boundary_catches() {
        let mut boundary = RenderErrorBoundary::new();
        let result: Result<(), &RenderError> =
            boundary.execute(|| Err(RenderError::LayoutError("test error".to_string())));
        assert!(result.is_err());
        assert!(boundary.has_error());
        assert_eq!(boundary.error_count(), 1);
    }

    #[test]
    fn test_error_boundary_success() {
        let mut boundary = RenderErrorBoundary::new();
        let result = boundary.execute(|| Ok(42));
        assert!(result.is_ok());
        assert!(!boundary.has_error());
    }

    #[test]
    fn test_error_boundary_reset() {
        let mut boundary = RenderErrorBoundary::new();
        let _ = boundary.execute(|| Err::<(), _>(RenderError::Unknown("test".to_string())));
        assert!(boundary.has_error());

        boundary.reset();
        assert!(!boundary.has_error());
        assert_eq!(boundary.error_count(), 0);
    }

    #[test]
    fn test_error_boundary_max_errors() {
        let mut boundary = RenderErrorBoundary::with_options(ErrorBoundaryOptions {
            catch_errors: true,
            log_errors: false,
            max_errors: 3,
        });

        for _ in 0..3 {
            let _ = boundary.execute(|| Err::<(), _>(RenderError::Unknown("err".to_string())));
        }

        assert!(boundary.is_disabled());
    }

    #[test]
    fn test_fallback() {
        let boundary = RenderErrorBoundary::new().with_fallback("Something went wrong".to_string());
        assert_eq!(boundary.get_fallback(), None);
    }
}
