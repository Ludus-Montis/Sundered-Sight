use super::{CoordinateError, WorldDistance};
use crate::numeric::positive_zero;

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
            metres: positive_zero(metres),
        })
    }

    /// Return the coordinate in metres.
    pub fn metres(self) -> f64 {
        self.metres
    }

    /// This coordinate raised by `distance`. A distance is never negative, so the result is
    /// never lower.
    ///
    /// # Errors
    /// - [`CoordinateError::OutOfRange`] if the result is past [`Self::LIMIT_METRES`].
    pub fn raise_by(self, distance: WorldDistance) -> Result<WorldCoordinate, CoordinateError> {
        self.offset_by(distance.metres())
    }

    /// This coordinate lowered by `distance`. A distance is never negative, so the result is
    /// never higher.
    ///
    /// # Errors
    /// - [`CoordinateError::OutOfRange`] if the result is past -[`Self::LIMIT_METRES`].
    pub fn lower_by(self, distance: WorldDistance) -> Result<WorldCoordinate, CoordinateError> {
        self.offset_by(-distance.metres())
    }

    pub(crate) fn offset_by(self, metres: f64) -> Result<Self, CoordinateError> {
        Self::from_metres(self.metres + metres)
    }
}

#[cfg(test)]
#[path = "world_coordinate.tests.rs"]
mod tests;
