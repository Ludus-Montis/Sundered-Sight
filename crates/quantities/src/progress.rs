//! How far along something is, from 0 to 1 inclusive (spec 0006, 3a.3 R8).
//!
//! A [`Progress`] is checked once, when it is made, so code that takes one never has to
//! check its range again. It is for blending one position toward another, such as how far
//! the clock is toward the next tick.

mod progress_error;

pub use progress_error::ProgressError;

/// How far along something is: 0 is not started, 1 is complete, and anything between is
/// that share of the way.
///
/// Always finite and within 0 to 1 inclusive; [`Progress::new`] refuses anything else.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Progress {
    value: f64,
}

impl Progress {
    /// Not started: 0.
    pub const NONE: Progress = Self { value: 0.0 };

    /// All the way: 1.
    pub const COMPLETE: Progress = Self { value: 1.0 };

    /// Progress from a share of the way, from 0 to 1 inclusive.
    ///
    /// # Errors
    /// [`ProgressError::NotFinite`] if `value` is NaN or infinite;
    /// [`ProgressError::OutOfRange`] if it is below 0 or above 1.
    pub fn new(value: f64) -> Result<Self, ProgressError> {
        if !value.is_finite() {
            Err(ProgressError::NotFinite)
        } else if !(0.0..=1.0).contains(&value) {
            Err(ProgressError::OutOfRange)
        } else {
            Ok(Self { value })
        }
    }

    /// The share of the way, from 0 to 1 inclusive.
    pub fn value(self) -> f64 {
        self.value
    }
}
