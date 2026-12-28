/// Why terrain could not be created, filled or read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TerrainError {
    /// The spacing between terrain samples is zero.
    ZeroSpacing,
    /// The spacing is so fine that grid indices at the edge of the world would overflow.
    TooFine,
    /// A corner of the bounds to read isn't on a sample point.
    OffGrid,
    /// The region to fill has zero thickness on some axis, so it holds nothing.
    NoVolume,
}
