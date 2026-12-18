/// A point in three-dimensional space, in metres, with no validation: internal maths only.
///
/// It may lie beyond the world limit (terrain grid points one spacing past a fill do).
/// Anything in the world is a [`WorldPosition`](super::WorldPosition).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Point {
    /// The point's x-coordinate.
    pub x: f64,
    /// The point's y-coordinate.
    pub y: f64,
    /// The point's z-coordinate.
    pub z: f64,
}
