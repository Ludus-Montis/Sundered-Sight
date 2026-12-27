use observation::{Observation, PresenceNumber, SenseKind, Subject};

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
    /// The presence `observation` is about, as the sense that made it knows it.
    pub(crate) fn of(observation: &Observation) -> Self {
        let Subject::Presence(number) = observation.noticed.subject;
        Self {
            sense: observation.sense,
            number,
        }
    }
}
