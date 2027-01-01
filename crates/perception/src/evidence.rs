use form::{PlaceForm, RegionIndex};
use observation::{Noticed, Observation};

use super::SensedPresence;

/// What an observation is evidence of, as perception keys its beliefs: a presence as one sense
/// knows it, or a place by where it is (Decision 0086-2). Private to perception, so binding
/// evidence to beliefs later changes nothing outside it (Decision 0108-2).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Evidence {
    /// A presence, by the sense that follows it and that sense's number for it.
    Presence(SensedPresence),
    /// A terrain region, by its index: the same place whichever sense reports it.
    Region(RegionIndex),
    /// The character's own body, felt by its body sense: one for the character (Decision
    /// 0184-14).
    OwnBody,
}

impl Evidence {
    /// What `observation` is evidence of, if a belief is keyed by it: a presence, a place or
    /// the character's own body.
    /// `None` for a contact, which perception judges by where it is instead (Decision 0130-3).
    pub(crate) fn of(observation: &Observation) -> Option<Self> {
        match &observation.noticed {
            Noticed::Presence { number, .. } => Some(Self::Presence(SensedPresence::new(
                observation.sense,
                *number,
            ))),
            Noticed::Place(PlaceForm::Region(volume)) => Some(Self::Region(volume.region())),
            Noticed::Body { .. } => Some(Self::OwnBody),
            Noticed::Contact { .. } => None,
        }
    }
}
