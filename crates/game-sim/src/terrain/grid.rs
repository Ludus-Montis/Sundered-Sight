mod grid_index;
mod grid_spacing;

pub(super) use grid_index::GridIndex;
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

    /// The material at `position`, or `None` in open air. Interpolates the eight grid
    /// points around `position`; it is solid where the result is zero or below, and takes
    /// the material of the nearest of those points that is solid. Materials never blend.
    pub(super) fn sample(&self, position: WorldPosition) -> Option<Material> {
        let spacing = self.spacing;
        let base = GridIndex::new(
            Self::index_below(position.x, spacing),
            Self::index_below(position.y, spacing),
            Self::index_below(position.z, spacing),
        );
        // How far `position` is across its grid cube along each axis, from 0 to 1.
        let corner = base.point(spacing);
        let tx = (position.x.metres() - corner.x) / spacing.metres();
        let ty = (position.y.metres() - corner.y) / spacing.metres();
        let tz = (position.z.metres() - corner.z) / spacing.metres();

        let density = |dx, dy, dz| self.density_at(base.offset(dx, dy, dz));
        let along_x = |dy, dz| Self::lerp(density(0, dy, dz), density(1, dy, dz), tx);
        let along_y = |dz| Self::lerp(along_x(0, dz), along_x(1, dz), ty);
        if Self::lerp(along_y(0), along_y(1), tz) > 0.0 {
            return None;
        }

        self.nearest_solid(base, &CORNERS, (tx, ty, tz))
    }

    /// Every upward-facing surface in the vertical column through `x`, `y`, highest first.
    /// Interpolates the four grid columns around `x`, `y`; a surface is wherever the
    /// density rises from solid (zero or below) at one grid height to open air at the next.
    /// The elevation is where the density crosses zero between them, and the material is
    /// that of the nearest solid grid point at the lower height.
    pub(super) fn surfaces_at(&self, x: WorldCoordinate, y: WorldCoordinate) -> Vec<Surface> {
        let spacing = self.spacing;
        let (bx, by) = (Self::index_below(x, spacing), Self::index_below(y, spacing));
        let corner = GridIndex::new(bx, by, 0).point(spacing);
        let tx = (x.metres() - corner.x) / spacing.metres();
        let ty = (y.metres() - corner.y) / spacing.metres();

        // Only heights with something stored in one of the four columns can be solid:
        // anywhere else, all four read as open air.
        let heights: BTreeSet<i64> = COLUMNS
            .iter()
            .flat_map(|&(dx, dy, _)| {
                let (i, j) = (bx + i64::from(dx), by + i64::from(dy));
                self.samples
                    .range(GridIndex::new(i, j, i64::MIN)..=GridIndex::new(i, j, i64::MAX))
                    .map(|(index, _)| index.z())
            })
            .collect();

        let density = |z: i64| {
            let at = |dx, dy| self.density_at(GridIndex::new(bx + dx, by + dy, z));
            Self::lerp(
                Self::lerp(at(0, 0), at(1, 0), tx),
                Self::lerp(at(0, 1), at(1, 1), tx),
                ty,
            )
        };

        heights
            .iter()
            .rev()
            .filter_map(|&z| {
                let (below, above) = (density(z), density(z + 1));
                if below > 0.0 || above <= 0.0 {
                    return None;
                }
                let base = GridIndex::new(bx, by, z);
                // Positive: `above` is open air and `below` is not.
                let rise = -below / (above - below);
                let metres = base.point(spacing).z + rise * spacing.metres();
                // Always in range for terrain inside the world: even a top on the limit
                // interpolates to the limit, never past it.
                let elevation = WorldCoordinate::from_metres(metres).ok()?;
                let material = self.nearest_solid(base, &COLUMNS, (tx, ty, 0.0))?;
                Some(Surface {
                    elevation,
                    material,
                })
            })
            .collect()
    }

    /// The material of the solid grid point nearest `fraction` (how far across the cube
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
}

#[cfg(test)]
#[path = "grid.tests.rs"]
mod tests;
