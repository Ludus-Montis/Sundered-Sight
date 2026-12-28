use observation::{PresenceNumber, SenseKind};

/// A presence as one sense knows it: the key perception looks a belief up by. Several can
/// point to one belief once senses are bound (Decision 0086-2).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct SensedPresence {
    /// The sense that follows it.
    sense: SenseKind,
    /// That sense's number for it.
    number: PresenceNumber,
}

impl SensedPresence {
    /// Presence `number`, as `sense` knows it.
    pub(crate) fn new(sense: SenseKind, number: PresenceNumber) -> Self {
        Self { sense, number }
    }
}
