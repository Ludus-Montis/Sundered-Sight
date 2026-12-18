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
    /// `region` follows [`WorldBounds::contains`]: each axis includes its minimum and
    /// excludes its maximum, so filling two adjacent regions leaves no gap or overlap.
    pub fn fill(&mut self, region: WorldBounds, material: Material) {
        self.grid.fill(region, material);
    }

    /// The material at `position`, or `None` if nothing solid is there (open air).
    ///
    /// `position` is continuous; the answer comes from the terrain sample that contains it.
    pub fn sample(&self, _position: WorldPosition) -> Option<Material> {
        None
    }

    /// Every surface in the vertical column through `x`, `y`: each place where open air
    /// rests on solid terrain, with its elevation and the material underfoot.
    ///
    /// Empty if the column holds no solid terrain. A column can hold more than one
    /// surface, such as a floor under an overhang.
    pub fn surfaces_at(&self, _x: WorldCoordinate, _y: WorldCoordinate) -> Vec<Surface> {
        Vec::new()
    }
}
