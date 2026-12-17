use super::CoordinateError;

/// A place on one world axis, in metres.
///
/// Signed and finite, within ±[`Self::LIMIT_METRES`]. `-0.0` is stored as `0.0`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct WorldCoordinate {
    metres: f64,
}

impl WorldCoordinate {
    /// The largest magnitude a coordinate may have, in metres (inclusive).
    ///
    /// A precision choice: at 1e9 m, f64 values are still about 0.12 µm apart, and the
    /// distance between any two in-limit positions stays finite.
    pub const LIMIT_METRES: f64 = 1e9;

    /// Create a new world coordinate from metres.
    ///
    /// # Errors
    /// - [`CoordinateError::NotFinite`] if the coordinate is not finite (NaN or infinity).
    /// - [`CoordinateError::OutOfRange`] if the coordinate is outside the world limits.
    pub fn from_metres(metres: f64) -> Result<Self, CoordinateError> {
        if !metres.is_finite() {
            return Err(CoordinateError::NotFinite);
        }

        // World coordinates are limited to an inclusive range.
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

#[cfg(test)]
#[path = "world_coordinate.tests.rs"]
mod tests;
