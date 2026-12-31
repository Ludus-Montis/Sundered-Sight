use form::{Feature, PlaceForm};
use quantities::progress::Progress;
use view::{BeliefContent, BeliefLocation};

use super::KeyframePair;

/// What the interpolator keeps of one belief between ticks: a presence's last two locations,
/// to blend between, or what doesn't move: a place's latest form, a patch or a look (Decision
/// 0108-2).
#[derive(Debug)]
pub(crate) enum Keyframes {
    /// A presence's location at the last two ticks, and what was made out of it at the
    /// latest, which isn't blended (Decision 0169-3).
    Presence(KeyframePair, Vec<Feature>),
    /// A place's latest form: nothing to blend.
    Place(PlaceForm),
    /// A patch or a look, which stays as it was last held.
    Still(BeliefContent),
}

impl Keyframes {
    /// A belief recorded for the first time: a presence starts still where it is.
    pub(crate) fn still(content: BeliefContent) -> Self {
        match content {
            BeliefContent::Presence { location, features } => {
                Self::Presence(KeyframePair::still(location), features)
            }
            BeliefContent::Place(form) => Self::Place(form),
            still @ (BeliefContent::Patch { .. } | BeliefContent::Look { .. }) => {
                Self::Still(still)
            }
        }
    }

    /// After a tick: a presence's latest location becomes its previous, and `content` its
    /// latest. A place takes its new form; anything that changed kind starts afresh.
    pub(crate) fn shift(self, content: BeliefContent) -> Self {
        match (self, content) {
            (Self::Presence(mut pair, _), BeliefContent::Presence { location, features }) => {
                pair.shift(location);
                Self::Presence(pair, features)
            }
            (_, content) => Self::still(content),
        }
    }

    /// The belief's content `by` of the way from its previous tick to its latest: a presence
    /// blended, a place as it is (its volume shared, not copied).
    ///
    /// Cost: a presence clones what was made out of it, no allocation while that is nothing.
    pub(crate) fn between(&self, by: Progress) -> BeliefContent {
        match self {
            Self::Presence(pair, features) => BeliefContent::Presence {
                location: blend(pair, by),
                features: features.clone(),
            },
            Self::Place(form) => BeliefContent::Place(form.clone()),
            Self::Still(content) => content.clone(),
        }
    }
}

fn blend(pair: &KeyframePair, by: Progress) -> BeliefLocation {
    let BeliefLocation::At { at: from, .. } = pair.previous();
    let BeliefLocation::At { at: to, precision } = pair.latest();
    BeliefLocation::At {
        at: from.toward(to, by),
        precision,
    }
}
