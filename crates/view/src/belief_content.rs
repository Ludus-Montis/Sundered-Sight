use std::sync::Arc;

use form::{BodyShape, Feature, PlaceForm};

use crate::{BeliefLocation, Reading};

/// What a belief holds, by kind (Decision 0108-2): something present and where it is, a
/// place and its form, a patch of a surface, or a look, each of the last two with what it is
/// taken to be.
#[derive(Clone, Debug, PartialEq)]
pub enum BeliefContent {
    /// Something present, followed over time: a creature, an object.
    Presence {
        /// Where the character believes it is, as precisely as it knows.
        location: BeliefLocation,
        /// What was made out of it: its look, read through the `Look` belief with these
        /// features, as a place's look is (Decision 0169-3). Empty while nothing is made out.
        features: Vec<Feature>,
        /// The character's own body, felt by its body sense (Decision 0184-14): the shape of
        /// its parts, shared; its pose comes as an update of its own. `None` for any other
        /// presence.
        own_body: Option<Arc<BodyShape>>,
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
    /// character takes what looks so to be (Decision 0130-5 point 5), and what touch found
    /// it to be, once felt (Decisions 0130-10, 0130-11).
    Look {
        /// The look, as sight made it out: a palette entry's features.
        features: Vec<Feature>,
        /// What it is taken to be.
        reading: Reading,
    },
}
