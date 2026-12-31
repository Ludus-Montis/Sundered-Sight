use form::SenseKind;

use crate::KnownKind;

/// A kind something is taken to be, and the sense that took it so (Decision 0130-11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guess {
    /// The kind it is taken to be.
    pub kind: KnownKind,
    /// The sense that says so.
    pub by: SenseKind,
}
