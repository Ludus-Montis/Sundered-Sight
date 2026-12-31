use super::ForceError;
use crate::numeric::positive_zero;

/// How hard something pushes: newtons, finite and never negative. A body's strength is one.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Force {
    newtons: f64,
}

impl Force {
    /// Creates a force from a finite, non-negative value in newtons.
    ///
    /// # Errors
    /// - [`ForceError::NotFinite`] if the value is NaN or infinite.
    /// - [`ForceError::Negative`] if the value is below zero.
    pub fn from_newtons(value: f64) -> Result<Force, ForceError> {
        if !value.is_finite() {
            Err(ForceError::NotFinite)
        } else if value < 0.0 {
            Err(ForceError::Negative)
        } else {
            Ok(Self {
                newtons: positive_zero(value),
            })
        }
    }

    /// Returns the force in newtons.
    pub fn newtons(self) -> f64 {
        self.newtons
    }
}
