/// Why terrain could not be created.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TerrainError {
    /// The spacing between terrain samples is zero.
    ZeroSpacing,
    /// The requested terrain resolution is too fine.
    TooFine,
}
