//! The patches the client holds, for the probe, how one is worded, and what a ping reads
//! (spec 0130, 3b.2; Decisions 0130-1, 0130-3). Read from the beliefs the session sends,
//! never the world.

use std::collections::BTreeMap;

use api::Update;
use bevy::prelude::Resource;
use form::{Feature, SenseKind};
use quantities::spatial::WorldPosition;
use view::{BeliefContent, BeliefId, BeliefLocation, KnownFeature};

/// How far the probe looks for a patch from where it points.
const PATCH_METRES: f64 = 0.5;

/// What a ping hit: the kind of belief drawn where it struck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pinged {
    /// The terrain a place is drawn as.
    Surface,
    /// A creature's marker, which a presence is drawn as.
    Creature,
}

/// What a ping that hit `pinged` at `at` says: a surface by the patch held nearest there, or
/// "not touched" if none is near; a creature as one, until slice 4 makes out more of it.
pub fn reading(pinged: Pinged, at: WorldPosition, patches: &Patches) -> &'static str {
    match pinged {
        Pinged::Surface => patches.nearest(at).map_or("not touched", patch_reading),
        Pinged::Creature => "a creature",
    }
}

/// How a patch is worded: its hardness, by how it is known and the middle of its bands, as a
/// fraction of the scale (below 0.3 soft, below 0.55 firm, else hard); "felt nothing" with no
/// hardness.
pub fn patch_reading(features: &[KnownFeature]) -> &'static str {
    let hardness = features.iter().find_map(|known| match known.feature {
        Feature::Hardness(bands) => Some((bands.middle(), known.by)),
        Feature::Colour(_)
        | Feature::Roughness(_)
        | Feature::Coarseness(_)
        | Feature::Slipperiness(_) => None,
    });
    let Some((middle, by)) = hardness else {
        return "felt nothing";
    };
    let level = if middle < 0.3 {
        0
    } else if middle < 0.55 {
        1
    } else {
        2
    };
    let words = match by {
        SenseKind::Touch => ["felt soft", "felt firm", "felt hard"],
        SenseKind::Sight => ["looks soft", "looks firm", "looks hard"],
    };
    words.get(level).copied().unwrap_or("felt nothing")
}

/// The patches the client has been sent, by belief id: where each is and what is held of it.
#[derive(Resource, Default)]
pub struct Patches {
    held: BTreeMap<BeliefId, (WorldPosition, Vec<KnownFeature>)>,
}

impl Patches {
    /// Follows one update: a patch added or changed is held as it now is, one removed is
    /// dropped. Other beliefs are ignored.
    pub fn apply(&mut self, update: &Update) {
        match update {
            Update::Add(belief) | Update::Change(belief) => match &belief.content {
                BeliefContent::Patch {
                    location: BeliefLocation::At { at, .. },
                    features,
                    ..
                } => {
                    self.held.insert(belief.id, (*at, features.clone()));
                }
                BeliefContent::Presence { .. } | BeliefContent::Place(_) => {}
            },
            Update::Remove(id) => {
                self.held.remove(id);
            }
        }
    }

    /// What is held of the patch nearest `at`, if one is within a patch's size.
    ///
    /// Cost: O(n) in n patches held, walked once; asked only while the probe is held.
    pub fn nearest(&self, at: WorldPosition) -> Option<&[KnownFeature]> {
        self.held
            .values()
            .map(|(place, features)| (place.distance_to(at).metres(), features))
            .filter(|(metres, _)| *metres <= PATCH_METRES)
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
            .map(|(_, features)| features.as_slice())
    }
}
