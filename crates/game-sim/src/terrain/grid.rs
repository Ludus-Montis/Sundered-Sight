mod grid_index;
mod grid_spacing;

pub(super) use grid_index::GridIndex;
pub use grid_spacing::GridSpacing;

use std::collections::BTreeMap;

use super::{Material, Point, Sample, TerrainError, WorldBounds, WorldCoordinate, WorldDistance};

/// The terrain's storage: density samples at every grid point near something solid.
/// Points with no sample are open air, one spacing from anything solid.
pub(super) struct Grid {
    spacing: GridSpacing,
    samples: BTreeMap<GridIndex, Sample>,
}

impl Grid {
    /// An empty grid: open air everywhere.
    pub(super) const fn new(spacing: GridSpacing) -> Self {
        Self {
            spacing,
            samples: BTreeMap::new(),
        }
    }

    /// Makes `region` solid `material`: every grid point within one spacing of it keeps the
    /// smaller of its density and its distance to `region`, and points inside or on
    /// `region` take `material`. A region of zero thickness changes nothing.
    pub(super) fn fill(&mut self, region: WorldBounds, material: Material) {
        let (min, max) = (region.min(), region.max());
        // `WorldBounds` already rules out min > max, but `>=` keeps fill safe if that
        // guarantee ever loosens: an empty or inverted region changes nothing.
        if min.x >= max.x || min.y >= max.y || min.z >= max.z {
            return;
        }

        let spacing = self.spacing;
        // Every grid point within one spacing of the region, and possibly one more, which
        // the distance check below skips.
        let around =
            |low, high| Self::index_below(low, spacing) - 1..=Self::index_below(high, spacing) + 1;
        let (xs, ys, zs) = (
            around(min.x, max.x),
            around(min.y, max.y),
            around(min.z, max.z),
        );

        for x in xs {
            for y in ys.clone() {
                for z in zs.clone() {
                    let index = GridIndex::new(x, y, z);
                    let distance = Self::box_signed_distance(index.point(spacing), region);
                    if distance > spacing.metres() {
                        continue;
                    }

                    let sample = self.samples.entry(index).or_insert(Sample {
                        density: spacing.metres(),
                        material: None,
                    });
                    sample.density = sample.density.min(distance);
                    if distance <= 0.0 {
                        sample.material = Some(material);
                    }
                }
            }
        }
    }

    /// The sample stored at `index`, if any.
    #[cfg(test)]
    fn sample_at(&self, index: GridIndex) -> Option<Sample> {
        self.samples.get(&index).copied()
    }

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

    // pub fn lerp(a, b, t) -> f64 {
    //     a + (b - a) * t
    // }
}

#[cfg(test)]
#[path = "grid.tests.rs"]
mod tests;
