/// Why a [`WorldCoordinate`](super::WorldCoordinate) could not be created.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CoordinateError {
    /// The coordinate is not finite.
    NotFinite,
    /// The coordinate is beyond ±[`WorldCoordinate::LIMIT_METRES`](super::WorldCoordinate::LIMIT_METRES).
    OutOfRange,
}
