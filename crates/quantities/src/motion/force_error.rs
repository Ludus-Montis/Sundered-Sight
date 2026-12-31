/// Why a value can't be a force.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ForceError {
    /// The value, or one of its parts, is NaN or infinite.
    NotFinite,
    /// The value is below zero.
    Negative,
}
