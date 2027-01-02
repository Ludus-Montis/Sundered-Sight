use std::sync::Arc;

use form::{BodyShape, PlaceForm, Pose};

use super::{ContactPart, Feature, PerceivedPosition, PresenceNumber};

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
    /// Where a part of the observer's body met something, and what was made out there.
    Contact {
        /// Which part of the body met it.
        part: ContactPart,
        /// Where they met.
        position: PerceivedPosition,
        /// The cues the sense made out there: one per property it reaches.
        features: Vec<Feature>,
    },
    /// The observer's own body, as its body sense feels it (Decision 0184-14): the shape of its
    /// parts and elements, shared rather than copied, its pose, and where its feet are.
    Body {
        /// Its parts and elements on their joint tree.
        shape: Arc<BodyShape>,
        /// How it is posed, in the world's axes from its feet.
        pose: Pose,
        /// Where its feet are.
        position: PerceivedPosition,
    },
}
