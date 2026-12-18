#![cfg_attr(
    not(test),
    expect(dead_code, reason = "fill and sample use these in step 3")
)]

mod grid_index;
mod grid_spacing;

pub(super) use grid_index::GridIndex;
pub use grid_spacing::GridSpacing;

use super::{Point, TerrainError, WorldBounds, WorldCoordinate, WorldDistance};

pub(super) struct Grid {
    spacing: GridSpacing,
    samples: BTreeMap<GridIndex, Sample>,
}

impl Grid {
    /// The index of the grid sample at or below `coordinate` along one axis, for samples
    /// `spacing` apart starting from 0: `floor(coordinate / spacing)`. A coordinate exactly on
    /// a sample gives that sample's index; negative coordinates give negative indices.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "`as` saturates; in-limit coordinates at any sensible spacing fit in i64"
    )]
    pub(super) fn index_below(coordinate: WorldCoordinate, spacing: GridSpacing) -> i64 {
        (coordinate.metres() / spacing.metres()).floor() as i64
    }

    /// How far `point` is from the surface of `region`: negative inside (the distance to
    /// the nearest face), zero on a face, positive outside (the distance to the nearest
    /// face, edge or corner).
    pub(super) fn box_signed_distance(point: Point, region: WorldBounds) -> f64 {
        let qx = Self::axis_distance(point.x, region.min().x, region.max().x);
        let qy = Self::axis_distance(point.y, region.min().y, region.max().y);
        let qz = Self::axis_distance(point.z, region.min().z, region.max().z);

        let clamp_out_x = Self::clamp_to_zero(qx);
        let clamp_out_y = Self::clamp_to_zero(qy);
        let clamp_out_z = Self::clamp_to_zero(qz);
        let max_distance = qx.max(qy).max(qz);

        let outside =
            (clamp_out_x * clamp_out_x + clamp_out_y * clamp_out_y + clamp_out_z * clamp_out_z)
                .sqrt();
        let inside = max_distance.min(0.0);

        outside + inside
    }

    fn axis_distance(coordinate: f64, min: WorldCoordinate, max: WorldCoordinate) -> f64 {
        (min.metres() - coordinate).max(coordinate - max.metres())
    }

    fn clamp_to_zero(value: f64) -> f64 {
        value.max(0.0)
    }

    // pub(super) fn fill(&mut self, )

    // pub fn lerp(a, b, t) -> f64 {
    //     a + (b - a) * t
    // }
}

#[cfg(test)]
#[path = "grid.tests.rs"]
mod tests;
