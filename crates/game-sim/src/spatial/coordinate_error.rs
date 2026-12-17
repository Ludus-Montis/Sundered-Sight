/// An error indicating that a coordinate is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CoordinateError {
    /// The coordinate is not finite.
    NotFinite,
    /// The coordinate is out of range.
    OutOfRange,
}
