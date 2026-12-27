use super::Material;

use quantities::spatial::SurfaceDistance;

/// What the grid stores at one point: its signed distance to the nearest surface (negative
/// or zero inside solid ground, positive in open air), and the material there if solid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Sample {
    pub(super) density: SurfaceDistance,
    pub(super) material: Option<Material>,
}
