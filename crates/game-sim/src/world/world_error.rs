/// Why the world can't act on a request about one of its entities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorldError {
    /// No entity in this world has the given [`EntityId`](super::EntityId).
    UnknownEntity,
}
