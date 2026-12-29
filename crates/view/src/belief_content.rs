use form::{Feature, PlaceForm};

use crate::BeliefLocation;

/// What a belief holds, by kind (Decision 0108-2): something present and where it is, a
/// place and its form, or a patch the character has felt. It mirrors what a sense notices.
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
    /// A patch of a surface the character has felt, and how it felt (Decision 0130-3).
    FeltPatch {
        /// Where the patch is, within its size.
        location: BeliefLocation,
        /// What touch made out there: one feature per property it reaches.
        felt: Vec<Feature>,
        /// Whether it stood out when felt, from the nearest patch felt before: the frontend
        /// cues it.
        stood_out: bool,
    },
}
