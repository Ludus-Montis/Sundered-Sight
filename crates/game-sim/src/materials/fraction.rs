use std::{error::Error, fmt};

/// A value from 0 to 1, both allowed: how far along an axis something lies, as content gives
/// a texture axis (Decision 0130-4). Senses band it as they band a hardness's fraction.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Fraction {
    value: f64,
}

impl Fraction {
    /// The fraction `value`.
    ///
    /// # Errors
    /// - [`FractionError::NotFinite`] if `value` is NaN or infinite.
    /// - [`FractionError::OutOfRange`] if it lies outside 0 to 1.
    pub fn new(value: f64) -> Result<Fraction, FractionError> {
        if !value.is_finite() {
            return Err(FractionError::NotFinite);
        }
        if !(0.0..=1.0).contains(&value) {
            return Err(FractionError::OutOfRange);
        }
        Ok(Fraction { value })
    }

    /// `value`, held to 0 to 1: for a value already known to lie there, such as where a
    /// hardness lies on its scale, so no error is left to handle.
    pub(crate) fn clamped(value: f64) -> Fraction {
        Fraction {
            value: value.clamp(0.0, 1.0),
        }
    }

    /// Its value, from 0 to 1.
    pub fn value(self) -> f64 {
        self.value
    }
}

/// Why a value isn't a fraction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FractionError {
    /// NaN or infinite.
    NotFinite,
    /// Outside 0 to 1.
    OutOfRange,
}

impl fmt::Display for FractionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotFinite => "a fraction must be a finite number",
            Self::OutOfRange => "a fraction must lie from 0 to 1",
        })
    }
}

impl Error for FractionError {}
