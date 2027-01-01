/// Why a value can't be an impulse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImpulseError {
    /// The value, or one of its parts, is NaN or infinite.
    NotFinite,
}
