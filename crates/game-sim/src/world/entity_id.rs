/// Names one entity in a `World`. Opaque: only the world hands them out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityId(pub(super) u64);

impl EntityId {
    /// The id's number, for crates that name an entity in their own terms, such as an observer id.
    pub fn number(self) -> u64 {
        self.0
    }
}
