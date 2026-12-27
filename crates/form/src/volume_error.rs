/// Why a [`SampledVolume`](super::SampledVolume) could not be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolumeError {
    /// The samples aren't exactly the region's 18³: its own and both aprons.
    WrongCount,
}
