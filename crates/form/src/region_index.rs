use quantities::spatial::{CoordinateError, WorldBounds, WorldCoordinate, WorldPosition};

use crate::spacing::{APRON_METRES, REGION_METRES, SPACING_METRES};

/// Which terrain region: a cube 16 samples a side (4 m), fixed in world space (Decision
/// 0108-1). Region (0, 0, 0) owns [0, 4) m on each axis. It says where, and nothing more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RegionIndex {
    /// Which 4 m along x.
    pub x: i64,
    /// Which 4 m along y.
    pub y: i64,
    /// Which 4 m along z.
    pub z: i64,
}

impl RegionIndex {
    /// The region whose owned cube holds `position`.
    pub fn containing(position: WorldPosition) -> Self {
        Self {
            x: axis_index(position.x),
            y: axis_index(position.y),
            z: axis_index(position.z),
        }
    }

    /// Every region from the one containing the bounds' minimum to the one containing their
    /// maximum, in index order, so a face on the far edge isn't dropped.
    ///
    /// Cost: one entry per region covered; callers cover what a sense reads, never the world.
    pub fn covering(bounds: WorldBounds) -> Vec<Self> {
        let (low, high) = (
            Self::containing(bounds.min()),
            Self::containing(bounds.max()),
        );
        let mut regions = Vec::new();
        for x in low.x..=high.x {
            for y in low.y..=high.y {
                for z in low.z..=high.z {
                    regions.push(Self { x, y, z });
                }
            }
        }
        regions
    }

    /// The region's sample points, its two-sample apron included: region (0, 0, 0) runs from
    /// -0.5 m to 4.25 m on each axis.
    ///
    /// # Errors
    /// - [`CoordinateError::OutOfRange`] if the region reaches beyond the world limit.
    pub fn sampled_bounds(self) -> Result<WorldBounds, CoordinateError> {
        let corner = |offset: f64| -> Result<WorldPosition, CoordinateError> {
            let axis = |index: i64| WorldCoordinate::from_metres(origin(index) + offset);
            Ok(WorldPosition::new(
                axis(self.x)?,
                axis(self.y)?,
                axis(self.z)?,
            ))
        };
        // Its own samples start at its origin, so the last is one spacing short of the next
        // region's origin; the apron reaches as far again on each side.
        let (min, max) = (
            corner(-APRON_METRES)?,
            corner(REGION_METRES - SPACING_METRES + APRON_METRES)?,
        );
        // Never inverted: every axis's minimum is below its maximum. The error can't happen,
        // and is mapped only so that no `Result` is unwrapped.
        WorldBounds::new(min, max).map_err(|_| CoordinateError::OutOfRange)
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "`as` saturates, and in-limit coordinates over 4 m fit in i64"
)]
fn axis_index(coordinate: WorldCoordinate) -> i64 {
    (coordinate.metres() / REGION_METRES).floor() as i64
}

#[expect(
    clippy::cast_precision_loss,
    reason = "region indices within the world limit are far below 2^53, so convert exactly"
)]
fn origin(index: i64) -> f64 {
    index as f64 * REGION_METRES
}
