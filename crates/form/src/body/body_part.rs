use super::{PartId, Shape};
use quantities::spatial::{Direction, Rotation, WorldDisplacement};

/// A surface element fixed to a part (Decision 0184-12): where it sits and how it is turned, in
/// its part's frame, and its shape.
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    /// Where it sits, from its part's joint.
    pub at: WorldDisplacement,
    /// How it is turned in its part's frame.
    pub turn: Rotation,
    /// Its shape, an ellipsoid.
    pub shape: Shape,
}

/// One part of a body: the part it hangs from, where, its core's shape and its elements.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyPart {
    /// The part it hangs from; `None` for the root.
    pub parent: Option<PartId>,
    /// Where its joint is, in its parent's frame from the parent's joint.
    pub joint: WorldDisplacement,
    /// The way its core runs from its joint, in its own frame: down for a leg, up for the
    /// spine, forward for a foot.
    pub along: Direction,
    /// Its core's shape, from its joint along `along`.
    pub core: Shape,
    /// The surface elements fixed to it.
    pub elements: Vec<Element>,
}
