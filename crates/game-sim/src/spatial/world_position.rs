use super::{WorldCoordinate, WorldDistance};

/// A position in 3D world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldPosition {
    /// x coordinate in world space.
    pub x: WorldCoordinate,
    /// y coordinate in world space.
    pub y: WorldCoordinate,
    /// z coordinate in world space.
    pub z: WorldCoordinate,
}

impl WorldPosition {
    /// Creates a world position from its x, y, and z coordinates.
    pub fn new(x: WorldCoordinate, y: WorldCoordinate, z: WorldCoordinate) -> Self {
        Self { x, y, z }
    }

    /// Calculates the distance to another world position.
    pub fn distance_to(self, other: Self) -> WorldDistance {
        WorldDistance::between(self, other)
    }
}
