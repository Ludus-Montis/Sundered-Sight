/// An error indicating that spatial bounds are invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BoundsError {
    /// The bounds' minimum coordinate is greater than its maximum coordinate.
    Inverted,
}
