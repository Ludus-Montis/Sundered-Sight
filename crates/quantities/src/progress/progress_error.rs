/// Why a number can't be a [`Progress`](super::Progress).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProgressError {
    /// The number is NaN or infinite.
    NotFinite,
    /// The number is finite but below 0 or above 1.
    OutOfRange,
}
