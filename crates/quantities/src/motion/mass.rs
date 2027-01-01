use super::MassError;

/// How much matter a body has: kilograms, finite and above zero, so it can always be divided by.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Mass {
    kilograms: f64,
}

impl Mass {
    /// Creates a mass from a finite value in kilograms, above zero.
    ///
    /// # Errors
    /// - [`MassError::NotFinite`] if the value is NaN or infinite.
    /// - [`MassError::NotPositive`] if the value is zero or below.
    pub fn from_kilograms(value: f64) -> Result<Mass, MassError> {
        if !value.is_finite() {
            Err(MassError::NotFinite)
        } else if value <= 0.0 {
            Err(MassError::NotPositive)
        } else {
            Ok(Self { kilograms: value })
        }
    }

    /// Returns the mass in kilograms.
    pub fn kilograms(self) -> f64 {
        self.kilograms
    }
}
