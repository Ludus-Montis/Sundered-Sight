/// Why one pose can't be blended with another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoseError {
    /// The poses are of bodies with different numbers of parts.
    Mismatch,
}
