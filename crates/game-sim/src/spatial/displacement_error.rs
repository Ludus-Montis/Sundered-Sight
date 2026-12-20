/// Why three values can't be a displacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DisplacementError {
    /// A part is NaN or infinite.
    NotFinite,
}
