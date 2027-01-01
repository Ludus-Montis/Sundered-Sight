use std::collections::BTreeSet;

use super::{COLUMNS, Grid, GridIndex, Surface, axis_metres};
use crate::spatial::{SurfaceDistance, WorldCoordinate};

/// The terrain in one vertical column, through a point's X and Y: its surfaces, and
/// whether a stretch of it is open air.
///
/// Reads the terrain there once, so asking it several questions (where to stand, then
/// whether there is room above) costs one read. It borrows the terrain, so it never
/// outlives a change to it.
pub struct Column<'t> {
    grid: &'t Grid,
    /// The grid column at or below the point along X and Y.
    base: (i64, i64),
    /// How far the point is across the grid cell from `base`, from 0 to 1 per axis.
    across: (f64, f64),
    /// Every grid height with a stored sample in the four grid columns around the point.
    heights: BTreeSet<i64>,
}

impl<'t> Column<'t> {
    /// The column through `x`, `y`.
    ///
    /// Cost: reads every sample in the four grid columns around `x`, `y` and merges their
    /// heights, O(h log h) in time and O(h) in space for `h` stored heights there.
    pub(super) fn new(grid: &'t Grid, x: WorldCoordinate, y: WorldCoordinate) -> Self {
        let (bx, tx) = grid.locate(x);
        let (by, ty) = grid.locate(y);
        Self {
            grid,
            base: (bx, by),
            across: (tx, ty),
            heights: grid.stored_heights(bx, by),
        }
    }

    /// Every upward-facing surface in the column, highest first: each place where open
    /// air rests on solid terrain, with its elevation and the material underfoot.
    ///
    /// A surface is wherever the density rises from solid (zero or below) at one grid
    /// height to open air at the next. The elevation is where the density crosses zero
    /// between them, and the material is that of the nearest solid grid point at the
    /// lower height. Empty if the column holds no solid terrain.
    ///
    /// Cost: two densities per stored height, O(h).
    pub fn surfaces(&self) -> Vec<Surface> {
        let spacing = self.grid.spacing;
        let (bx, by) = self.base;
        let (tx, ty) = self.across;
        self.heights
            .iter()
            .rev()
            .filter_map(|&z| {
                let rise = Grid::crossing(self.density(z), self.density(z + 1))?;
                let metres = axis_metres(z, spacing) + rise * spacing.metres();
                // Always in range for terrain inside the world: even a top on the limit
                // interpolates to the limit, never past it.
                let elevation = WorldCoordinate::from_metres(metres).ok()?;
                let base = GridIndex::new(bx, by, z);
                let material = self.grid.nearest_solid(base, &COLUMNS, (tx, ty, 0.0))?;
                Some(Surface {
                    elevation,
                    material,
                })
            })
            .collect()
    }

    /// Whether the column is open air above `above`, up to and including `up_to`. An
    /// empty range (`above` at or over `up_to`) is clear.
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
    /// Cost: one density per stored height in the range, O(h).
    pub fn is_clear(&self, above: WorldCoordinate, up_to: WorldCoordinate) -> bool {
        if above >= up_to {
            return true;
        }
        let (low, _) = self.grid.locate(above);
        let (high, t_high) = self.grid.locate(up_to);
        let open_at_top =
            !Grid::lerp(self.density(high), self.density(high + 1), t_high).is_solid();
        // Within one grid cell no stored height lies inside the range: the top decides. An
        // inverted range would panic, so it is never asked for.
        open_at_top
            && (low >= high
                || self
                    .heights
                    .range(low + 1..=high)
                    .all(|&z| !self.density(z).is_solid()))
    }

    /// The column's density at grid height `z`.
    fn density(&self, z: i64) -> SurfaceDistance {
        let (bx, by) = self.base;
        self.grid.column_density(bx, by, self.across, z)
    }
}
