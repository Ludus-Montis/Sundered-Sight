use form::PerceivedColour;
use quantities::spatial::WorldPosition;

/// One triangle of a mesh, as the checks read it: its corners in world space, and the colour
/// its face was drawn in. Any mesher's output converts to these, so every mesher is checked alike.
#[derive(Debug, Clone, PartialEq)]
pub struct Triangle {
    /// Its three corners.
    pub corners: [WorldPosition; 3],
    /// The colour its face was drawn in.
    pub colour: PerceivedColour,
}
