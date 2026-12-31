use form::SenseKind;

use crate::KnownKind;

/// What something is taken to be, and how (Decision 0130-5 point 8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guess {
    /// The kind it is taken to be.
    pub kind: KnownKind,
    /// The sense that says so: by the look of it, or by the feel of it.
    pub by: SenseKind,
    /// Whether by what was felt elsewhere on its look, rather than here (Decision 0130-9).
    pub elsewhere: bool,
}
