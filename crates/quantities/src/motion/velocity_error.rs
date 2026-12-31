/// Why a value can't be a velocity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VelocityError {
    /// The value, or one of its parts, is NaN or infinite.
    NotFinite,
}
