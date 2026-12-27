/// How many times the terrain has changed, so a sense can tell whether to look again
/// (Decision 0108-4). Opaque: revisions are only compared, and a later one is greater.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TerrainRevision(u64);

impl TerrainRevision {
    /// The revision of terrain that has never changed.
    pub(super) const FIRST: Self = Self(0);

    /// The revision after this one. Saturates rather than wrapping: after 2^64 changes
    /// every later one reads as the same revision.
    pub(super) fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}
