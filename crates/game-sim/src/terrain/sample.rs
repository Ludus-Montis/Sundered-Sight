use super::TerrainSample;
use crate::materials::MaterialId;

use crate::spatial::SurfaceDistance;

/// What the grid stores at one point: its signed distance to the nearest surface (negative
/// or zero inside solid ground, positive in open air), and the material there if solid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Sample {
    pub(super) density: SurfaceDistance,
    pub(super) material: Option<MaterialId>,
}

impl Sample {
    /// What the terrain reports of this stored sample: no material in open air.
    pub(super) fn report(self) -> TerrainSample {
        TerrainSample {
            distance: self.density,
            material: self.material.filter(|_| self.density.is_solid()),
        }
    }
}
