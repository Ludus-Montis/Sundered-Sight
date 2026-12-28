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
}

impl Evidence {
    /// What `observation` is evidence of.
    pub(crate) fn of(observation: &Observation) -> Self {
        match &observation.noticed {
            Noticed::Presence { number, .. } => {
                Self::Presence(SensedPresence::new(observation.sense, *number))
            }
            Noticed::Place(PlaceForm::Region(volume)) => Self::Region(volume.region()),
        }
    }
}
