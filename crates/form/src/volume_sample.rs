use quantities::spatial::SurfaceDistance;

use crate::EntryIndex;

/// What is seen at one sample point of a region: how far it is from the nearest surface, and
/// the entry of its volume's palette that says what was made out there (Decision 0110-1).
/// Solidity is the distance's alone: a solid sample may have nothing made out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeSample {
    /// Negative inside solid, positive in open air.
    pub distance: SurfaceDistance,
    /// What was made out here: an entry of the volume's palette.
    pub entry: EntryIndex,
}
