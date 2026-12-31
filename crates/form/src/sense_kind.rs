/// The sense an observation came from, and so how a feature in a belief is known. Kept in
/// `form` beside `Feature`, so observations and beliefs share it (Decision 0130-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SenseKind {
    /// Seeing.
    Sight,
    /// Touching: what the body meets (Decision 0130-3).
    Touch,
    /// Hearing the echoes of sound to make out surfaces (Decision 0110-1). No sense reports
    /// it yet; it stands for a second sense in perception's tests (#169 fix 5), and a sense
    /// reports it once a step settles one (#179).
    Echolocation,
}
