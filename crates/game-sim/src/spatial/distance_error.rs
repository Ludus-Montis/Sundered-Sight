/// Why a [`WorldDistance`](super::WorldDistance) could not be created.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DistanceError {
    /// The distance is negative.
    Negative,
    /// The distance is not finite.
    NotFinite,
}
