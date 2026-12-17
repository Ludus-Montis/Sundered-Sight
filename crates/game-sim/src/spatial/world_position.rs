use super::{WorldCoordinate, WorldDistance};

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
}

#[cfg(test)]
#[path = "world_position.tests.rs"]
mod tests;
