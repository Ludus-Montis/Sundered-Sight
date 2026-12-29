/// The sense an observation came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SenseKind {
    /// Seeing.
    Sight,
    /// Touching: what the body meets (Decision 0130-3).
    Touch,
}
