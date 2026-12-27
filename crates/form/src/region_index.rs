use quantities::spatial::{CoordinateError, WorldBounds, WorldCoordinate, WorldPosition};

use crate::spacing::{REGION_METRES, SPACING_METRES};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RegionIndex {
    pub x: i64,
    pub y: i64,
    pub z: i64,
}

impl RegionIndex {
    pub fn containing(position: WorldPosition) -> Self {
        Self {
            x: axis_index(position.x),
            y: axis_index(position.y),
            z: axis_index(position.z),
        }
    }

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

    pub fn sampled_bounds(self) -> Result<WorldBounds, CoordinateError> {
        let corner = |offset: f64| -> Result<WorldPosition, CoordinateError> {
            let axis = |index: i64| WorldCoordinate::from_metres(origin(index) + offset);
            Ok(WorldPosition::new(
                axis(self.x)?,
                axis(self.y)?,
                axis(self.z)?,
            ))
        };
        let (min, max) = (corner(-SPACING_METRES)?, corner(REGION_METRES)?);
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
