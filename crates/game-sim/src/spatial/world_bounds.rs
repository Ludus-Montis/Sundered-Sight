use crate::spatial::WorldCoordinate;

use super::{bounds_error::BoundsError, world_position::WorldPosition};

/// Axis-aligned bounds defined by minimum and maximum world positions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldBounds {
    min: WorldPosition,
    max: WorldPosition,
}

impl WorldBounds {
    /// Creates a new world bounds from its minimum and maximum positions.
    ///
    /// # Errors
    /// - [`BoundsError::Inverted`] if `min` is greater than `max` on any axis. Equal is
    ///   allowed: a box of zero thickness is valid, and contains nothing.
    pub fn new(min: WorldPosition, max: WorldPosition) -> Result<Self, BoundsError> {
        if min.x > max.x || min.y > max.y || min.z > max.z {
            Err(BoundsError::Inverted)
        } else {
            Ok(Self { min, max })
        }
    }

    /// Whether the position is inside: each axis includes its minimum and excludes its
    /// maximum, so adjacent bounds share no point and leave no gap.
    pub fn contains(self, position: WorldPosition) -> bool {
        Self::axis_contains(self.min.x, self.max.x, position.x)
            && Self::axis_contains(self.min.y, self.max.y, position.y)
            && Self::axis_contains(self.min.z, self.max.z, position.z)
    }

    fn axis_contains(
        min: WorldCoordinate,
        max: WorldCoordinate,
        position: WorldCoordinate,
    ) -> bool {
        (min..max).contains(&position)
    }

    /// Returns the minimum position of the bounds.
    pub fn min(self) -> WorldPosition {
        self.min
    }

    /// Returns the maximum position of the bounds.
    pub fn max(self) -> WorldPosition {
        self.max
    }
}
