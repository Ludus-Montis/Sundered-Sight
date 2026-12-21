//! The ground of the world: its surfaces and what they are made of.
//!
//! Terrain is discretised, but entities are not: they keep continuous
//! [`WorldPosition`]s, and grid cells are never entity
//! positions. How terrain is stored stays private to this module.

mod grid;
mod material;
mod sample;
mod surface;
mod terrain_error;

use grid::{Grid, GridSpacing};
use sample::Sample;

pub use material::Material;
pub use surface::Surface;
pub use terrain_error::TerrainError;

use super::spatial::{Point, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition};

/// The world's terrain, sampled at a regular spacing.
pub struct Terrain {
    grid: Grid,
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
        })
    }

    /// Makes all terrain inside `region` solid `material`, replacing whatever was there.
    ///
    /// Filling only adds: nothing removes terrain yet.
    ///
    /// Faces land where `region` puts them, between grid points or on them; edges and corners
    /// round off within one grid spacing. Adjacent fills join into one solid, with no gap.
    pub fn fill(&mut self, region: WorldBounds, material: Material) {
        self.grid.fill(region, material);
    }

    /// The material at `position`, or `None` if nothing solid is there (open air).
    ///
    /// `position` is continuous: the answer interpolates the grid points around it, so faces
    /// between grid points are honoured rather than snapped to the grid.
    pub fn sample(&self, position: WorldPosition) -> Option<Material> {
        self.grid.sample(position)
    }

    /// Every surface in the vertical column through `x`, `y`: each place where open air
    /// rests on solid terrain, with its elevation and the material underfoot.
    ///
    /// Empty if the column holds no solid terrain. A column can hold more than one
    /// surface, such as a floor under an overhang.
    pub fn surfaces_at(&self, x: WorldCoordinate, y: WorldCoordinate) -> Vec<Surface> {
        self.grid.surfaces_at(x, y)
    }

    /// Whether the column at `x`, `y` is empty above `above`, up to and including `up_to`.
    ///
    /// `above` itself is left out, so ground that ends exactly there doesn't block. An empty
    /// range (`above` at or over `up_to`) is clear.
    pub fn is_clear(
        &self,
        x: WorldCoordinate,
        y: WorldCoordinate,
        above: WorldCoordinate,
        up_to: WorldCoordinate,
    ) -> bool {
        self.grid.is_clear(x, y, above, up_to)
    }
}
