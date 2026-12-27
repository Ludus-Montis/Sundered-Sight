use super::{GridSpacing, Point};
use crate::spatial::{WorldCoordinate, WorldPosition};

/// One point of the terrain grid, by its whole-number position along each axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GridIndex {
    x: i64,
    y: i64,
    z: i64,
}

impl GridIndex {
    /// The grid point `x`, `y`, `z` spacings from the origin along each axis.
    pub(super) const fn new(x: i64, y: i64, z: i64) -> Self {
        Self { x, y, z }
    }

    /// How many spacings up from the origin this grid point is.
    pub(super) const fn z(self) -> i64 {
        self.z
    }

    /// The grid point `dx`, `dy`, `dz` steps away from this one.
    pub(super) fn offset(self, dx: i64, dy: i64, dz: i64) -> Self {
        Self::new(self.x + dx, self.y + dy, self.z + dz)
    }

    /// Where this grid point is, in metres.
    pub(super) fn point(self, spacing: GridSpacing) -> Point {
        Point {
            x: axis_metres(self.x, spacing),
            y: axis_metres(self.y, spacing),
            z: axis_metres(self.z, spacing),
        }
    }
}

impl GridIndex {
    /// Where this grid point is in the world, or `None` if it lies beyond the world limit,
    /// as a grid point one spacing past a fill at the limit can.
    pub(super) fn position(self, spacing: GridSpacing) -> Option<WorldPosition> {
        let Point { x, y, z } = self.point(spacing);
        let coordinate = |metres| WorldCoordinate::from_metres(metres).ok();
        Some(WorldPosition::new(
            coordinate(x)?,
            coordinate(y)?,
            coordinate(z)?,
        ))
    }
}

/// Where grid index `index` is along one axis, in metres.
#[expect(
    clippy::cast_precision_loss,
    reason = "indices within the world limit are far below 2^53, so they convert exactly"
)]
pub(super) fn axis_metres(index: i64, spacing: GridSpacing) -> f64 {
    index as f64 * spacing.metres()
}

#[cfg(test)]
#[path = "grid_index.tests.rs"]
mod tests;
