use super::PartId;

/// Why parts can't be a body's shape, or a pose or eyes don't fit one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyShapeError {
    /// There are no parts.
    Empty,
    /// The first part hangs from another: the root must come first.
    RootNotFirst,
    /// This part, after the first, hangs from nothing: a body has one root.
    TwoRoots(PartId),
    /// This part hangs from one that doesn't come before it.
    ParentNotBefore(PartId),
    /// The pose has a turn for each of `turns` parts, the shape `parts` parts and its root.
    PoseDoesNotFit {
        /// How many turns the pose has.
        turns: usize,
        /// How many parts the shape has.
        parts: usize,
    },
    /// The shape has no such part.
    NoSuchPart(PartId),
}
