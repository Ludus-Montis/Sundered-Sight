use form::Look;
use quantities::spatial::WorldPosition;

/// One triangle of a mesh, as the checks read it: its corners in world space, and the look
/// of its face. Any mesher's output converts to these, so every mesher is checked alike.
#[derive(Debug, Clone, PartialEq)]
pub struct Triangle {
    /// Its three corners.
    pub corners: [WorldPosition; 3],
    /// How its face looks.
    pub look: Look,
}
