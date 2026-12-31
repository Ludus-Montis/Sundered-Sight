/// The sense an observation came from, and so how a feature in a belief is known, and which
/// of a creature's abilities it senses with (Decisions 0130-3, 0169-6). The one list of them:
/// [`SenseKind::ALL`] holds every one, in this order, so code that treats them alike loops
/// over it, and code that words or ranks each one matches over it without a wildcard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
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

impl SenseKind {
    /// Every sense, in order.
    pub const ALL: [SenseKind; 3] = [
        SenseKind::Sight,
        SenseKind::Touch,
        SenseKind::Echolocation,
    ];
}

#[cfg(test)]
#[path = "sense_kind.tests.rs"]
mod tests;
