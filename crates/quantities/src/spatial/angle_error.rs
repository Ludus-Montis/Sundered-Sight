/// Why a value can't be an angle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AngleError {
    /// The value is NaN or infinite.
    NotFinite,
}
