use super::{CoordinateError, WorldCoordinate, WorldDisplacement, WorldDistance};
use crate::progress::Progress;

/// A position in 3D world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldPosition {
    /// Horizontal, along the world's X axis.
    pub x: WorldCoordinate,
    /// Horizontal, along the world's Y axis, at right angles to X.
    pub y: WorldCoordinate,
    /// Physical elevation: up and down, along the world's Z axis.
    pub z: WorldCoordinate,
}

impl WorldPosition {
    /// Creates a world position from its x, y, and z coordinates.
    pub fn new(x: WorldCoordinate, y: WorldCoordinate, z: WorldCoordinate) -> Self {
        Self { x, y, z }
    }

    /// The straight-line distance to `other`, through all three axes. Never fails.
    pub fn distance_to(self, other: Self) -> WorldDistance {
        WorldDistance::between(self, other)
    }

    /// This position moved by `displacement` along each axis.
    ///
    /// # Errors
    /// - [`CoordinateError::OutOfRange`] if the move would take any axis past
    ///   ±[`WorldCoordinate::LIMIT_METRES`]. The sum of an in-limit coordinate and a
    ///   finite displacement is always finite, so this is the only error.
    pub fn displaced_by(
        self,
        displacement: WorldDisplacement,
    ) -> Result<WorldPosition, CoordinateError> {
        Ok(Self::new(
            self.x.offset_by(displacement.x_metres())?,
            self.y.offset_by(displacement.y_metres())?,
            self.z.offset_by(displacement.z_metres())?,
        ))
    }

    /// The displacement that moves this position to `other`. Never fails.
    pub fn displacement_to(self, other: Self) -> WorldDisplacement {
        // Each coordinate is within ±LIMIT, so each difference is within ±2 × LIMIT: finite.
        WorldDisplacement::new(
            other.x.metres() - self.x.metres(),
            other.y.metres() - self.y.metres(),
            other.z.metres() - self.z.metres(),
        )
    }

    /// `by` of the way from here to `other`: here at [`Progress::NONE`], `other` at
    /// [`Progress::COMPLETE`].
    #[must_use]
    pub fn toward(self, other: Self, by: Progress) -> Self {
        let part = self.displacement_to(other).scaled(by);
        // Can't fail: a point between two positions in the world is in the world. Should
        // rounding ever nudge it over the limit, the destination stands in.
        self.displaced_by(part).unwrap_or(other)
    }
}

#[cfg(test)]
#[path = "world_position.tests.rs"]
mod tests;
