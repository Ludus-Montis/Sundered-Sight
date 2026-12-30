use std::{error::Error, fmt};

use super::Fraction;

/// How hard a material is, on our own authored scale from 0 to 10, ordered like Mohs
/// (Decision 0094-3). Rules compare and band it; none treats it as a force.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Hardness {
    scale: f64,
}

/// The ends of the scale, both allowed.
const SOFTEST: f64 = 0.0;
const HARDEST: f64 = 10.0;

impl Hardness {
    /// A hardness of `scale`.
    ///
    /// # Errors
    /// - [`HardnessError::NotFinite`] if `scale` is NaN or infinite.
    /// - [`HardnessError::OutOfRange`] if it lies outside 0 to 10.
    pub fn from_scale(scale: f64) -> Result<Hardness, HardnessError> {
        if !scale.is_finite() {
            return Err(HardnessError::NotFinite);
        }
        if !(SOFTEST..=HARDEST).contains(&scale) {
            return Err(HardnessError::OutOfRange);
        }
        Ok(Hardness { scale })
    }

    /// Its value on the scale.
    pub fn scale(self) -> f64 {
        self.scale
    }

    /// Where it lies on the scale, from 0 (softest) to 1 (hardest): what a sense bands
    /// (Decision 0130-3).
    pub fn fraction(self) -> Fraction {
        Fraction::clamped((self.scale - SOFTEST) / (HARDEST - SOFTEST))
    }
}

/// Why a value isn't a hardness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HardnessError {
    /// NaN or infinite.
    NotFinite,
    /// Outside 0 to 10.
    OutOfRange,
}

impl fmt::Display for HardnessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotFinite => "a hardness must be a finite number",
            Self::OutOfRange => "a hardness must lie on the scale from 0 to 10",
        })
    }
}

impl Error for HardnessError {}
