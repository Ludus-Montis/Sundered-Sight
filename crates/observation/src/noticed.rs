use form::PlaceForm;

use super::{Feature, PerceivedPosition, PresenceNumber};

/// What a sense makes out of one thing: the part of an observation that is the sense's own.
/// It comes in kinds, each carrying exactly what it has (Decision 0108-2); an occurrence joins
/// with the first sense that reports one.
#[derive(Clone, Debug, PartialEq)]
pub enum Noticed {
    /// Something present that the sense follows over time.
    Presence {
        /// The observer's own number for it, for this sense (Decision 0086-2).
        number: PresenceNumber,
        /// Where the sense places it, and how far off that may be.
        position: PerceivedPosition,
        /// The cues the sense made out; none until 3b.
        features: Vec<Feature>,
    },
    /// A part of space, in the form the sense saw it: a terrain region's volume.
    Place(PlaceForm),
}
