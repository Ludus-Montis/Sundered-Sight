use std::{error::Error, fmt};

/// Why a frontend stopped other than by the player quitting (Decision 0112-2). It wraps the
/// frontend's own error, opaque to `api`, and returns it as its [`source`](Error::source), so
/// a binary can report every cause in the chain.
#[derive(Debug)]
pub struct FrontendError {
    source: Box<dyn Error + Send + Sync>,
}

impl FrontendError {
    /// A frontend error wrapping `source`: the frontend's own error, or a message, as `&str`
    /// and `String` convert into one.
    pub fn new(source: impl Into<Box<dyn Error + Send + Sync>>) -> Self {
        Self {
            source: source.into(),
        }
    }
}

impl fmt::Display for FrontendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the frontend stopped: {}", self.source)
    }
}

impl Error for FrontendError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.source.as_ref())
    }
}
