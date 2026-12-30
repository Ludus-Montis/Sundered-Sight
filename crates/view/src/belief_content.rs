use form::{Feature, PlaceForm};

use std::sync::Arc;

use quantities::spatial::WorldPosition;

use crate::{BeliefLocation, Reading};

/// What a belief holds, by kind (Decision 0108-2): something present and where it is, a
/// place and its form, a patch of a surface, a look, or a stretch of surface guessed from a
/// patch beside it, each of the last three with what it is taken to be.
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
        /// What the character makes of it: what was made out there, each with the senses
        /// that made it out, and what it is taken to be.
        reading: Reading,
        /// Whether it stood out when it was made out: against what its look led the character
        /// to expect, or else from the nearest patch before (Decision 0130-5 point 6). The
        /// frontend cues it.
        stood_out: bool,
    },
    /// A look: one set of features sight made out, wherever it is seen, and what the
    /// character takes what looks so to be (Decision 0130-5 point 5).
    Look {
        /// The look, as sight made it out: a palette entry's features.
        features: Vec<Feature>,
        /// What it is taken to be.
        reading: Reading,
    },
    /// A stretch of surface joined to a felt patch, guessed by what was felt there (spec
    /// 0130, 3b.3b settled points 2 and 8).
    Stretch {
        /// Its surface samples, shared rather than copied: a couple of hundred, sent on
        /// every frame a belief is.
        samples: Arc<[WorldPosition]>,
        /// What it is taken to be.
        reading: Reading,
    },
}
