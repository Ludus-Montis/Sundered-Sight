use form::PlaceForm;

use crate::BeliefLocation;

/// What a belief holds, by kind (Decision 0108-2): something present and where it is, or a
/// place and its form. It mirrors what a sense notices.
#[derive(Clone, Debug, PartialEq)]
pub enum BeliefContent {
    /// Something present, followed over time: a creature, an object.
    Presence {
        /// Where the character believes it is, as precisely as it knows.
        location: BeliefLocation,
    },
    /// A part of space, in the form it was seen: a terrain region's volume, shared rather
    /// than copied.
    Place(PlaceForm),
}
