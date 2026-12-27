use form::PlaceForm;

use crate::PresenceNumber;

use super::{Feature, PerceivedPosition};

/// What a sense makes out of one thing: the part of an observation that is the sense's own.
#[derive(Clone, Debug, PartialEq)]
pub enum Noticed {
    Presence {
        number: PresenceNumber,
        position: PerceivedPosition,
        features: Vec<Feature>,
    },
    Place(PlaceForm),
}
