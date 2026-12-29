mod column;
mod grid_index;
mod grid_spacing;

use std::collections::{BTreeMap, BTreeSet};

pub use column::Column;
pub(super) use grid_index::GridIndex;
pub use grid_spacing::GridSpacing;
use quantities::progress::Progress;

use super::{Sample, Surface, TerrainError, point::Point, terrain_sample::TerrainSample};
use crate::materials::MaterialId;
use crate::spatial::{SurfaceDistance, WorldBounds, WorldCoordinate, WorldPosition};
use grid_index::axis_metres;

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

const ON_GRID: f64 = 1e-9; // how close to a grid point, in spacings, counts as on it

/// The terrain's storage: density samples at every grid point near something solid.
/// Points with no sample are open air, one spacing from anything solid.
#[derive(Debug)]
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
    pub(super) fn fill(&mut self, region: WorldBounds, material: MaterialId) {
        // `WorldBounds` already rules out min > max, but `>=` keeps fill safe if that
        // guarantee ever loosens: an empty or inverted region changes nothing.
        if !region.has_volume() {
            return;
        }

        let (min, max) = (region.min(), region.max());

        let spacing = self.spacing;
        let air = SurfaceDistance::outside(spacing.distance());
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
                    // A grid point past the world limit holds nothing: nothing is there.
                    let Some(at) = index.position(spacing) else {
                        continue;
                    };
                    let distance = region.signed_distance_to(at);
                    if distance > air {
                        continue;
                    }

                    let sample = self.samples.entry(index).or_insert(Sample {
                        density: air,
                        material: None,
                    });
                    sample.density = sample.density.min(distance);
                    if distance.is_solid() {
                        sample.material = Some(material);
                    }
                }
            }
        }
    }

    /// The material at `position`, or `None` in open air. Interpolates the eight grid
    /// points around `position`; it is solid where the result is zero or below, and takes
    /// the material of the nearest of those points that is solid. Materials never blend.
    pub(super) fn sample(&self, position: WorldPosition) -> Option<MaterialId> {
        let (bx, tx) = self.locate(position.x);
        let (by, ty) = self.locate(position.y);
        let (bz, tz) = self.locate(position.z);
        let density = Self::lerp(
            self.column_density(bx, by, (tx, ty), bz),
            self.column_density(bx, by, (tx, ty), bz + 1),
            tz,
        );
        if !density.is_solid() {
            return None;
        }
        self.nearest_solid(GridIndex::new(bx, by, bz), &CORNERS, (tx, ty, tz))
    }

    /// The terrain in the vertical column through `x`, `y`.
    pub(super) fn column(&self, x: WorldCoordinate, y: WorldCoordinate) -> Column<'_> {
        Column::new(self, x, y)
    }

    pub(super) fn spacing(&self) -> GridSpacing {
        self.spacing
    }

    pub(super) fn read_block(
        &self,
        bounds: WorldBounds,
        out: &mut Vec<TerrainSample>,
    ) -> Result<(), TerrainError> {
        let (x0, y0, z0) = self.on_grid(bounds.min())?;
        let (x1, y1, z1) = self.on_grid(bounds.max())?;
        out.clear(); // only after both corners check out
        for x in x0..=x1 {
            for y in y0..=y1 {
                self.read_column(x, y, (z0, z1), out);
            }
        }
        Ok(())
    }

    /// Storage keeps a column's samples together, in z order, so one range walks them all.
    fn read_column(&self, x: i64, y: i64, (z0, z1): (i64, i64), out: &mut Vec<TerrainSample>) {
        let air = TerrainSample {
            distance: SurfaceDistance::outside(self.spacing.distance()),
            material: None,
        };
        let mut stored = self
            .samples
            .range(GridIndex::new(x, y, z0)..=GridIndex::new(x, y, z1))
            .peekable();
        for z in z0..=z1 {
            let here = stored.next_if(|(index, _)| index.z() == z);
            out.push(here.map_or(air, |(_, sample)| sample.report()));
        }
    }

    fn on_grid(&self, position: WorldPosition) -> Result<(i64, i64, i64), TerrainError> {
        let axis = |coordinate| {
            let (index, across) = self.locate(coordinate);
            if across < ON_GRID {
                Ok(index)
            } else if across > 1.0 - ON_GRID {
                Ok(index + 1) // rounding put it just below the point
            } else {
                Err(TerrainError::OffGrid)
            }
        };
        Ok((axis(position.x)?, axis(position.y)?, axis(position.z)?))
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
    fn column_density(&self, bx: i64, by: i64, (tx, ty): (f64, f64), z: i64) -> SurfaceDistance {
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
    fn crossing(below: SurfaceDistance, above: SurfaceDistance) -> Option<f64> {
        let (b, a) = (below.metres(), above.metres());
        // `a - b` is positive here, so the division is safe.
        (below.is_solid() && !above.is_solid()).then(|| -b / (a - b))
    }

    /// The material of the solid grid point nearest `tx`, `ty`, `tz` (how far across the cube
    /// from `base`, 0 to 1 per axis) among `offsets` from `base`, or `None` if none is solid.
    fn nearest_solid(
        &self,
        base: GridIndex,
        offsets: &[(i32, i32, i32)],
        (tx, ty, tz): (f64, f64, f64),
    ) -> Option<MaterialId> {
        offsets
            .iter()
            .filter_map(|&(dx, dy, dz)| {
                let sample = self
                    .samples
                    .get(&base.offset(dx.into(), dy.into(), dz.into()))?;
                let material = sample.material.filter(|_| sample.density.is_solid())?;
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
    fn density_at(&self, index: GridIndex) -> SurfaceDistance {
        self.samples.get(&index).map_or(
            SurfaceDistance::outside(self.spacing.distance()),
            |sample| sample.density,
        )
    }

    /// Straight-line interpolation from `a` (at `t` = 0) to `b` (at `t` = 1); equal ends give
    /// exactly that value. `t` is how far across a grid cell, which rounding may put a hair
    /// outside 0 to 1, so it is held to that range.
    fn lerp(a: SurfaceDistance, b: SurfaceDistance, t: f64) -> SurfaceDistance {
        // `t` is never NaN (a coordinate's offset over a spacing above zero); were it, the
        // blend would start from `a`.
        let by = Progress::new(t.clamp(0.0, 1.0)).unwrap_or(Progress::NONE);
        a.toward(b, by)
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
