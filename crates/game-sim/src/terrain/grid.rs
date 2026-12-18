mod grid_spacing;
pub use grid_spacing::GridSpacing;

use super::{Material, TerrainError, WorldCoordinate, WorldDistance};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) struct GridIndex {
    x: i64,
    y: i64,
    z: i64,
}

pub(super) struct Sample {
    _density: f64,
    _material: Option<Material>,
}

// struct Point {
//     x: f64,
//     y: f64,
//     z: f64,
// }

/// The index of the grid sample at or below `coordinate` along one axis, for samples
/// `spacing` apart starting from 0: `floor(coordinate / spacing)`. A coordinate exactly on
/// a sample gives that sample's index; negative coordinates give negative indices.
///
/// # Preconditions
/// `spacing` must be non-zero. Zero spacing divides by zero, and the saturating cast turns
/// the result into `i64::MAX`, `i64::MIN` or (for a zero coordinate) `0` rather than failing.
#[expect(
    clippy::cast_possible_truncation,
    reason = "`as` saturates; in-limit coordinates at any sensible spacing fit in i64"
)]
pub(super) fn index_below(coordinate: WorldCoordinate, spacing: GridSpacing) -> i64 {
    (coordinate.metres() / spacing.metres()).floor() as i64
}

// pub fn box_signed_distance(point: Point, region: WorldBounds) -> f64 {
//     // Implementation for signed distance calculation
//     unimplemented!()
// }

// pub fn lerp(a, b, t) -> f64 {
//     a + (b - a) * t
// }

#[cfg(test)]
#[path = "grid.tests.rs"]
mod tests;
