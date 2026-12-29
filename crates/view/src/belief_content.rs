use form::PlaceForm;

use crate::{BeliefLocation, KnownFeature};

/// What a belief holds, by kind (Decision 0108-2): something present and where it is, a
/// place and its form, or a patch of a surface and what it is taken to be. It mirrors what a
/// sense notices.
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
    /// A patch of a surface, and what the character makes of it (Decision 0130-3): from touch
    /// in 3b.2, from any sense that reaches it later.
    Patch {
        /// Where the patch is, within its size.
        location: BeliefLocation,
        /// What was made out there, each with the sense that made it out.
        features: Vec<KnownFeature>,
        /// Whether it stood out when it was made out, from the nearest patch before: the
        /// frontend cues it.
        stood_out: bool,
    },
}
