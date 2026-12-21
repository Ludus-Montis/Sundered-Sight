/// Why three values can't be a direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DirectionError {
    /// All three parts are zero, so they point nowhere.
    Zero,
    /// A part is NaN or infinite.
    NotFinite,
}
