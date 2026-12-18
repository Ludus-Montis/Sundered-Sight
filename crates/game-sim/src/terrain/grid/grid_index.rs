use super::{GridSpacing, Point};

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
    #[expect(
        clippy::cast_precision_loss,
        reason = "indices within the world limit are far below 2^53, so they convert exactly"
    )]
    pub(super) fn point(self, spacing: GridSpacing) -> Point {
        let metres = spacing.metres();
        Point {
            x: self.x as f64 * metres,
            y: self.y as f64 * metres,
            z: self.z as f64 * metres,
        }
    }
}
