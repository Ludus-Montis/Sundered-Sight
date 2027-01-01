use quantities::spatial::{Rotation, WorldDisplacement};

/// Where something is and how it is turned, from a body's feet, in the world's axes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    /// Where it is.
    pub at: WorldDisplacement,
    /// How it is turned.
    pub turn: Rotation,
}
