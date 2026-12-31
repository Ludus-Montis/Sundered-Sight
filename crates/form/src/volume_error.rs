/// Why a [`SampledVolume`](super::SampledVolume) could not be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolumeError {
    /// The samples aren't exactly the region's 20³: its own and both aprons.
    WrongCount,
    /// A sample names an entry its palette doesn't have.
    UnknownEntry,
}
