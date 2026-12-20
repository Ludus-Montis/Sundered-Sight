/// Why a value can't be a speed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpeedError {
    /// The value is NaN or infinite.
    NotFinite,
    /// The value is below zero.
    Negative,
}
