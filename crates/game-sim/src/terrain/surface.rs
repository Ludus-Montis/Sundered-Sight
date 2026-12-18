use super::Material;
use super::WorldCoordinate;

/// A surface in the game world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surface {
    // For review: we will indicate material for a surface, how does this interact with other coverings like e.g. grass, or if interaction between e.g. wooden boards over a dirt floor? would that then just be collision based?
    /// The surface's physical elevation, along the world's Z axis.
    pub elevation: WorldCoordinate,
    /// What the surface is made of.
    pub material: Material,
}
