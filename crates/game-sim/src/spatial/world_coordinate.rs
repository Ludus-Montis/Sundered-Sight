use super::CoordinateError;

/// A position on a world-coordinate axis, stored in metres.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct WorldCoordinate {
    metres: f64,
}

impl WorldCoordinate {
    /// The maximum absolute distance, in metres, allowed for a world coordinate.
    pub const LIMIT_METRES: f64 = 1e9;

    /// Create a new world coordinate from metres.
    ///
    /// # Errors
    /// - [`CoordinateError::NotFinite`] if the coordinate is not finite (NaN or infinity).
    /// - [`CoordinateError::OutOfRange`] if the coordinate is outside the world limits.
    pub fn from_metres(metres: f64) -> Result<Self, CoordinateError> {
        if metres.is_nan() || !metres.is_finite() {
            return Err(CoordinateError::NotFinite);
        }

        // World coordinates are limited to a certain range.
        if metres.abs() > Self::LIMIT_METRES {
            return Err(CoordinateError::OutOfRange);
        }

        Ok(Self {
            // Store -0.0 as 0.0: they compare equal, but differ in their bits, and a later
            // `to_bits()`-based `Eq`/`Hash` must not see two zeros. (`== -0.0` also matches
            // 0.0, which is harmless.)
            metres: if metres == -0.0 { 0.0 } else { metres },
        })
    }

    /// Return the coordinate in metres.
    pub fn metres(self) -> f64 {
        self.metres
    }
}
