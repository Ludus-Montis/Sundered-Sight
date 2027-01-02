/// Why a value can't be a span of time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimeSpanError {
    /// The value is NaN or infinite.
    NotFinite,
    /// The value is below zero.
    Negative,
}
