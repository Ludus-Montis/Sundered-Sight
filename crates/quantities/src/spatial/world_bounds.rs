use super::{BoundsError, WorldCoordinate, WorldPosition};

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
    /// - [`BoundsError::Inverted`] if the minimum is greater than the maximum on any axis.
    ///   Equal is allowed: a box of zero thickness is valid, and contains nothing.
    pub fn new(min: WorldPosition, max: WorldPosition) -> Result<Self, BoundsError> {
        if min.x > max.x || min.y > max.y || min.z > max.z {
            Err(BoundsError::Inverted)
        } else {
            Ok(Self { min, max })
        }
    }

    /// The corner with the lowest coordinate on every axis. Each axis includes its minimum,
    /// so this corner is inside unless the bounds have zero thickness.
    pub fn min(self) -> WorldPosition {
        self.min
    }

    /// The corner with the highest coordinate on every axis. Each axis excludes its
    /// maximum, so this corner is never inside.
    pub fn max(self) -> WorldPosition {
        self.max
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
}

#[cfg(test)]
#[path = "world_bounds.tests.rs"]
mod tests;
