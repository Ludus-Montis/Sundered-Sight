use crate::materials::MaterialId;
use crate::spatial::WorldCoordinate;

/// A surface in the game world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surface {
    /// The surface's physical elevation, along the world's Z axis.
    pub elevation: WorldCoordinate,
    /// What the surface is made of.
    pub material: MaterialId,
}
