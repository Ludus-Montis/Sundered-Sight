/// Why the world can't act on a request about one of its entities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorldError {
    /// No entity in this world has the given [`EntityId`](super::EntityId).
    UnknownEntity,
}

impl std::fmt::Display for WorldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::UnknownEntity => "no such entity in this world",
        })
    }
}

impl std::error::Error for WorldError {}
