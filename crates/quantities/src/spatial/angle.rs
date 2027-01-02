use super::AngleError;

/// An angle, signed, in radians: how far something turns (spec 0184, 4.2). Always finite.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Angle {
    radians: f64,
}

impl Angle {
    /// No turn.
    pub const ZERO: Angle = Angle { radians: 0.0 };

    /// An angle of `radians`.
    ///
    /// # Errors
    /// - [`AngleError::NotFinite`] if `radians` is NaN or infinite.
    pub fn from_radians(radians: f64) -> Result<Angle, AngleError> {
        if radians.is_finite() {
            Ok(Self { radians })
        } else {
            Err(AngleError::NotFinite)
        }
    }

    /// An angle of `degrees`.
    ///
    /// # Errors
    /// - [`AngleError::NotFinite`] if `degrees` is NaN or infinite.
    pub fn from_degrees(degrees: f64) -> Result<Angle, AngleError> {
        Self::from_radians(degrees.to_radians())
    }

    /// An angle from a value this crate has shown finite, held within the finite range.
    pub(crate) fn clamped(radians: f64) -> Angle {
        let radians = if radians.is_nan() { 0.0 } else { radians };
        Self {
            radians: radians.clamp(-f64::MAX, f64::MAX),
        }
    }

    /// The angle in radians.
    pub fn radians(self) -> f64 {
        self.radians
    }

    /// The angle in degrees.
    pub fn degrees(self) -> f64 {
        self.radians.to_degrees()
    }

    /// This angle times `by`, held finite.
    #[must_use]
    pub fn scaled_by(self, by: f64) -> Angle {
        Self::clamped(self.radians * by)
    }

    /// This angle and `other` together.
    #[must_use]
    pub fn plus(self, other: Angle) -> Angle {
        Self::clamped(self.radians + other.radians)
    }

    /// This angle less `other`.
    #[must_use]
    pub fn less(self, other: Angle) -> Angle {
        Self::clamped(self.radians - other.radians)
    }
}
