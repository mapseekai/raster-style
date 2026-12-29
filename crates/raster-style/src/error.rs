use thiserror::Error;

/// Stable, cross-language error category and optional field location.
#[derive(Debug, Clone, Error)]
#[error("{code}: {message}")]
pub struct Error {
    /// Stable cross-language category, such as `E_JSON` or `E_LIMIT`.
    pub code: &'static str,
    /// Human-readable diagnostic; wording is not a stable API contract.
    pub message: String,
    /// Related field or schema resource; empty when no location is available.
    pub path: String,
}

impl Error {
    pub(crate) fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            path: String::new(),
        }
    }

    pub(crate) fn at(mut self, path: impl Into<String>) -> Self {
        self.path = path.into();
        self
    }
}

/// Result of a Raster Style operation using the SDK's error categories.
pub type Result<T> = std::result::Result<T, Error>;
