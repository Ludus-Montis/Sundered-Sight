use super::{BoundsError, SurfaceDistance, WorldCoordinate, WorldPosition};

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

    /// How far `position` is from the box's surface: negative inside, by the distance to the
    /// nearest face; zero on a face; positive outside, by the distance to the nearest face,
    /// edge or corner.
    ///
    /// Can't fail: positions are within the world limit, so every difference is at most twice
    /// it, and the distance is finite. Constant time.
    pub fn signed_distance_to(self, position: WorldPosition) -> SurfaceDistance {
        let gap = |p: WorldCoordinate, low: WorldCoordinate, high: WorldCoordinate| {
            (low.metres() - p.metres()).max(p.metres() - high.metres())
        };
        let (qx, qy, qz) = (
            gap(position.x, self.min.x, self.max.x),
            gap(position.y, self.min.y, self.max.y),
            gap(position.z, self.min.z, self.max.z),
        );
        let (ox, oy, oz) = (qx.max(0.0), qy.max(0.0), qz.max(0.0));
        let outside = (ox * ox + oy * oy + oz * oz).sqrt();
        let inside = qx.max(qy).max(qz).min(0.0);
        SurfaceDistance::finite(outside + inside)
    }

    // quantities: WorldBounds
    /// Whether the bounds hold any volume: thicker than zero on every axis.
    pub fn has_volume(self) -> bool {
        self.min.x < self.max.x && self.min.y < self.max.y && self.min.z < self.max.z
    }

    /// The smallest bounds holding both. Can't fail: each lowest minimum is no greater than
    /// the highest maximum.
    #[must_use]
    pub fn enclosing(self, other: Self) -> Self {
        let lower = |a: WorldCoordinate, b: WorldCoordinate| if b < a { b } else { a };
        let higher = |a: WorldCoordinate, b: WorldCoordinate| if b > a { b } else { a };
        Self {
            min: WorldPosition::new(
                lower(self.min.x, other.min.x),
                lower(self.min.y, other.min.y),
                lower(self.min.z, other.min.z),
            ),
            max: WorldPosition::new(
                higher(self.max.x, other.max.x),
                higher(self.max.y, other.max.y),
                higher(self.max.z, other.max.z),
            ),
        }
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
