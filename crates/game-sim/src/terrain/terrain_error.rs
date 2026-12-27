/// Why terrain could not be created.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TerrainError {
    /// The spacing between terrain samples is zero.
    ZeroSpacing,
    /// The spacing is so fine that grid indices at the edge of the world would overflow.
    TooFine,
    OffGrid,
}
