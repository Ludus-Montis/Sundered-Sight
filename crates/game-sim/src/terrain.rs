//! The ground of the world: its surfaces and what they are made of.
//!
//! Terrain is discretised, but entities are not: they keep continuous
//! [`WorldPosition`]s, and grid cells are never entity
//! positions. How terrain is stored stays private to this module.

mod grid;
mod material;
mod point;
mod sample;
mod surface;
mod terrain_error;
mod terrain_revision;
mod terrain_sample;

pub use grid::Column;
pub use material::Material;
pub use surface::Surface;
pub use terrain_error::TerrainError;
pub use terrain_revision::TerrainRevision;
pub use terrain_sample::TerrainSample;

use crate::spatial::{WorldBounds, WorldCoordinate, WorldDistance, WorldPosition};

use grid::{Grid, GridSpacing};
use sample::Sample;

/// The world's terrain, sampled at a regular spacing.
pub struct Terrain {
    grid: Grid,
    /// The smallest bounds holding every fill, or `None` before the first.
    extent: Option<WorldBounds>,
    /// Raised by each fill, so senses can tell when to look again.
    revision: TerrainRevision,
}

impl Terrain {
    /// Creates terrain whose samples are `spacing` apart.
    ///
    /// # Errors
    /// - [`TerrainError::ZeroSpacing`] if `spacing` is zero.
    /// - [`TerrainError::TooFine`] if `spacing` is too fine for grid indices to reach the
    ///   edge of the world without overflowing.
    pub fn new(spacing: WorldDistance) -> Result<Self, TerrainError> {
        Ok(Self {
            grid: Grid::new(GridSpacing::new(spacing)?),
            extent: None,
            revision: TerrainRevision::FIRST,
        })
    }

    /// Makes all terrain inside `region` solid `material`, replacing whatever was there.
    ///
    /// Filling only adds: nothing removes terrain yet.
    ///
    /// Faces land where `region` puts them, between grid points or on them; edges and corners
    /// round off within one grid spacing. Adjacent fills join into one solid, with no gap.
    /// Each fill raises the [`revision`](Self::revision) and grows the
    /// [`extent`](Self::extent).
    ///
    /// # Errors
    /// - [`TerrainError::NoVolume`] if `region` has zero thickness on any axis: it holds
    ///   nothing, so a flat fill is a mistake in what was written. The terrain, its extent and
    ///   its revision are left as they were.
    pub fn fill(&mut self, region: WorldBounds, material: Material) -> Result<(), TerrainError> {
        if !region.has_volume() {
            return Err(TerrainError::NoVolume);
        }

        self.grid.fill(region, material);
        self.extent = Some(
            self.extent
                .map_or(region, |extent| extent.enclosing(region)),
        );
        self.revision = self.revision.next();
        Ok(())
    }

    /// How far apart the terrain's samples are.
    pub fn spacing(&self) -> WorldDistance {
        self.grid.spacing().distance()
    }

    /// The smallest bounds holding everything filled, or `None` if nothing is.
    pub fn extent(&self) -> Option<WorldBounds> {
        self.extent
    }

    /// The terrain's revision: raised by each fill, never by reading.
    pub fn revision(&self) -> TerrainRevision {
        self.revision
    }

    /// Replaces `out`'s contents with the terrain's samples at every sample point in `bounds`,
    /// edges included: z fastest, then y, then x. Sight reads a region this way, into a
    /// buffer it reuses (Decision 0108-4).
    ///
    /// Cost: linear in the samples read, plus one range lookup in storage per column of
    /// them. Allocates only if `out` must grow.
    ///
    /// # Errors
    /// - [`TerrainError::OffGrid`] if a corner of `bounds` isn't a sample point; `out` is
    ///   then left as it was.
    pub fn read_block(
        &self,
        bounds: WorldBounds,
        out: &mut Vec<TerrainSample>,
    ) -> Result<(), TerrainError> {
        self.grid.read_block(bounds, out)
    }

    /// The material at `position`, or `None` if nothing solid is there (open air).
    ///
    /// `position` is continuous: the answer interpolates the grid points around it, so faces
    /// between grid points are honoured rather than snapped to the grid.
    pub fn sample(&self, position: WorldPosition) -> Option<Material> {
        self.grid.sample(position)
    }

    /// The terrain in the vertical column through `x`, `y`: its surfaces, and whether a
    /// stretch of it is open air. Reads the terrain there once, however many questions
    /// are asked of it.
    pub fn column(&self, x: WorldCoordinate, y: WorldCoordinate) -> Column<'_> {
        self.grid.column(x, y)
    }

    /// Every surface in the vertical column through `x`, `y`: each place where open air
    /// rests on solid terrain, with its elevation and the material underfoot.
    ///
    /// Empty if the column holds no solid terrain. A column can hold more than one
    /// surface, such as a floor under an overhang. Short for
    /// [`column`](Self::column)`(x, y).`[`surfaces`](Column::surfaces)`()`.
    pub fn surfaces_at(&self, x: WorldCoordinate, y: WorldCoordinate) -> Vec<Surface> {
        self.column(x, y).surfaces()
    }
}
