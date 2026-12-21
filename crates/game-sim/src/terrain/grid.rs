mod box_distance;
mod grid_index;
mod grid_spacing;

use box_distance::box_signed_distance;
pub(super) use grid_index::GridIndex;
use grid_index::axis_metres;
pub use grid_spacing::GridSpacing;

use std::collections::{BTreeMap, BTreeSet};

use super::{
    Material, Point, Sample, Surface, TerrainError, WorldBounds, WorldCoordinate, WorldDistance,
    WorldPosition,
};

/// The eight corners of a grid cube, as steps from its lowest corner.
const CORNERS: [(i32, i32, i32); 8] = [
    (0, 0, 0),
    (1, 0, 0),
    (0, 1, 0),
    (1, 1, 0),
    (0, 0, 1),
    (1, 0, 1),
    (0, 1, 1),
    (1, 1, 1),
];

/// The four vertical edges of a grid cube, as steps from its lowest corner.
const COLUMNS: [(i32, i32, i32); 4] = [(0, 0, 0), (1, 0, 0), (0, 1, 0), (1, 1, 0)];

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
                    let distance = box_signed_distance(index.point(spacing), region);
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

    /// The material at `position`, or `None` in open air. Interpolates the eight grid
    /// points around `position`; it is solid where the result is zero or below, and takes
    /// the material of the nearest of those points that is solid. Materials never blend.
    pub(super) fn sample(&self, position: WorldPosition) -> Option<Material> {
        let (bx, tx) = self.locate(position.x);
        let (by, ty) = self.locate(position.y);
        let (bz, tz) = self.locate(position.z);
        let density = Self::lerp(
            self.column_density(bx, by, (tx, ty), bz),
            self.column_density(bx, by, (tx, ty), bz + 1),
            tz,
        );
        if density > 0.0 {
            return None;
        }
        self.nearest_solid(GridIndex::new(bx, by, bz), &CORNERS, (tx, ty, tz))
    }

    /// Every upward-facing surface in the vertical column through `x`, `y`, highest first.
    /// Interpolates the four grid columns around `x`, `y`; a surface is wherever the
    /// density rises from solid (zero or below) at one grid height to open air at the next.
    /// The elevation is where the density crosses zero between them, and the material is
    /// that of the nearest solid grid point at the lower height.
    pub(super) fn surfaces_at(&self, x: WorldCoordinate, y: WorldCoordinate) -> Vec<Surface> {
        let (bx, tx) = self.locate(x);
        let (by, ty) = self.locate(y);
        self.stored_heights(bx, by)
            .iter()
            .rev()
            .filter_map(|&z| {
                let rise = Self::crossing(
                    self.column_density(bx, by, (tx, ty), z),
                    self.column_density(bx, by, (tx, ty), z + 1),
                )?;
                let metres = axis_metres(z, self.spacing) + rise * self.spacing.metres();
                // Always in range for terrain inside the world: even a top on the limit
                // interpolates to the limit, never past it.
                let elevation = WorldCoordinate::from_metres(metres).ok()?;
                let base = GridIndex::new(bx, by, z);
                let material = self.nearest_solid(base, &COLUMNS, (tx, ty, 0.0))?;
                Some(Surface {
                    elevation,
                    material,
                })
            })
            .collect()
    }

    /// Whether the column through `x`, `y` is open air above `above`, up to and including
    /// `up_to`. An empty range is clear.
    ///
    /// Exact, not sampled: along one column the interpolated density is a straight line
    /// between each pair of grid heights, and a straight line is lowest at an end. So the
    /// range holds solid only where the density is zero or below at a grid height inside it,
    /// or at `up_to`. Grid heights with no stored sample are open air, so only stored ones
    /// are checked. `above` itself is left out: ground ending exactly there (density zero)
    /// doesn't block, so footing needs no made-up "a little above". It expects `above` on a
    /// surface or in open air; solid just above an `above` that lies inside solid, within
    /// the same grid cell, isn't seen.
    ///
    /// Cost: building the column's stored heights reads every sample in its four grid
    /// columns, linear in the terrain's height there; then one density per stored height in
    /// the range.
    pub(super) fn is_clear(
        &self,
        x: WorldCoordinate,
        y: WorldCoordinate,
        above: WorldCoordinate,
        up_to: WorldCoordinate,
    ) -> bool {
        if above >= up_to {
            return true;
        }
        let (bx, tx) = self.locate(x);
        let (by, ty) = self.locate(y);
        let density = |z| self.column_density(bx, by, (tx, ty), z);
        let (low, _) = self.locate(above);
        let (high, t_high) = self.locate(up_to);
        let open_at_top = Self::lerp(density(high), density(high + 1), t_high) > 0.0;
        open_at_top
            && self
                .stored_heights(bx, by)
                .range(low + 1..=high)
                .all(|&z| density(z) > 0.0)
    }

    /// The grid index at or below `coordinate`, and how far `coordinate` is across the
    /// cell above it, from 0 to 1.
    fn locate(&self, coordinate: WorldCoordinate) -> (i64, f64) {
        let index = Self::index_below(coordinate, self.spacing);
        let across =
            (coordinate.metres() - axis_metres(index, self.spacing)) / self.spacing.metres();
        (index, across)
    }

    /// The density at grid height `z`, interpolated between the four grid columns from
    /// `bx`, `by` to `bx + 1`, `by + 1`, `tx` and `ty` of the way across.
    fn column_density(&self, bx: i64, by: i64, (tx, ty): (f64, f64), z: i64) -> f64 {
        let at = |dx, dy| self.density_at(GridIndex::new(bx + dx, by + dy, z));
        Self::lerp(
            Self::lerp(at(0, 0), at(1, 0), tx),
            Self::lerp(at(0, 1), at(1, 1), tx),
            ty,
        )
    }

    /// Every grid height with a stored sample in one of the four columns from `bx`, `by`
    /// to `bx + 1`, `by + 1`. Only these can be solid: elsewhere all four read as open air.
    fn stored_heights(&self, bx: i64, by: i64) -> BTreeSet<i64> {
        COLUMNS
            .iter()
            .flat_map(|&(dx, dy, _)| {
                let (i, j) = (bx + i64::from(dx), by + i64::from(dy));
                self.samples
                    .range(GridIndex::new(i, j, i64::MIN)..=GridIndex::new(i, j, i64::MAX))
                    .map(|(index, _)| index.z())
            })
            .collect()
    }

    /// How far up a grid cell the density crosses from solid to open air, from 0 to 1, or
    /// `None` unless `below` is solid (zero or below) and `above` is open air.
    fn crossing(below: f64, above: f64) -> Option<f64> {
        // `above - below` is positive here, so the division is safe.
        (below <= 0.0 && above > 0.0).then(|| -below / (above - below))
    }

    /// The material of the solid grid point nearest `tx`, `ty`, `tz` (how far across the cube
    /// from `base`, 0 to 1 per axis) among `offsets` from `base`, or `None` if none is solid.
    fn nearest_solid(
        &self,
        base: GridIndex,
        offsets: &[(i32, i32, i32)],
        (tx, ty, tz): (f64, f64, f64),
    ) -> Option<Material> {
        offsets
            .iter()
            .filter_map(|&(dx, dy, dz)| {
                let sample = self
                    .samples
                    .get(&base.offset(dx.into(), dy.into(), dz.into()))?;
                let material = sample.material.filter(|_| sample.density <= 0.0)?;
                let distance = (tx - f64::from(dx)).powi(2)
                    + (ty - f64::from(dy)).powi(2)
                    + (tz - f64::from(dz)).powi(2);
                Some((distance, material))
            })
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
            .map(|(_, material)| material)
    }

    /// The density at a grid point: its stored sample's, or open air one spacing from
    /// anything solid where nothing is stored.
    fn density_at(&self, index: GridIndex) -> f64 {
        self.samples
            .get(&index)
            .map_or(self.spacing.metres(), |sample| sample.density)
    }

    /// Straight-line interpolation from `a` (at `t` = 0) to `b` (at `t` = 1). Written as
    /// `a + t * (b - a)` so that equal ends give exactly that value.
    fn lerp(a: f64, b: f64, t: f64) -> f64 {
        a + t * (b - a)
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
}

#[cfg(test)]
#[path = "grid.tests.rs"]
mod tests;
