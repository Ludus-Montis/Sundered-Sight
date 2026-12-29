use quantities::spatial::SurfaceDistance;

use crate::materials::MaterialId;

/// The terrain at one sample point, as `Terrain::read_block` reports it to senses.
/// A report, not storage: how the terrain is stored stays private (Decision 0005).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerrainSample {
    /// Negative inside solid, positive in open air; at most one spacing in open air.
    pub distance: SurfaceDistance,
    /// The material there, or `None` in open air.
    pub material: Option<MaterialId>,
}
