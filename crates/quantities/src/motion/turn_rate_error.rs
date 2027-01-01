/// Why a value can't be a turn rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TurnRateError {
    /// The value, or one of its parts, is NaN or infinite.
    NotFinite,
    /// The value is zero or below.
    NotPositive,
}
