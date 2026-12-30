//! The patches the client holds, for the probe, and what a ping reads (spec 0130, 3b.2;
//! Decisions 0130-1, 0130-3). Read from the beliefs the session sends,
//! never the world.

use std::collections::BTreeMap;

use api::Update;
use bevy::prelude::Resource;
use form::{Feature, SenseKind};
use quantities::spatial::{WorldDistance, WorldPosition};
use view::{BeliefContent, BeliefId, BeliefLocation, KnownFeature};

use crate::wording::worded;

/// What a ping hit: the kind of belief drawn where it struck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pinged {
    /// The terrain a place is drawn as.
    Surface,
    /// A creature's marker, which a presence is drawn as.
    Creature,
}

/// What a ping that hit `pinged` at `at` says: a surface by the patch held nearest there, or
/// else by `look`, the features of the palette entry drawn where it struck, as known by
/// sight; a creature as one, until slice 4 makes out more of it.
pub fn reading(pinged: Pinged, at: WorldPosition, patches: &Patches, look: &[Feature]) -> String {
    match pinged {
        Pinged::Surface => patches
            .nearest(at)
            .map_or_else(|| worded(&seen(look)), worded),
        Pinged::Creature => "a creature".to_owned(),
    }
}

/// `look` as known by sight. THROWAWAY until 3b.3b: a place's palette doesn't say which sense
/// made it out, and only sight makes palettes now; perception's readings will say.
fn seen(look: &[Feature]) -> Vec<KnownFeature> {
    look.iter()
        .map(|&feature| KnownFeature {
            feature,
            by: SenseKind::Sight,
        })
        .collect()
}

/// The patches the client has been sent, by belief id: where each is, how far it reaches,
/// and what is held of it.
#[derive(Resource, Default)]
pub struct Patches {
    held: BTreeMap<BeliefId, Held>,
}

/// One patch, as the client holds it.
struct Held {
    at: WorldPosition,
    /// How far it reaches: its belief's precision, so its size lives in perception (#146).
    reach: WorldDistance,
    features: Vec<KnownFeature>,
}

impl Patches {
    /// Follows one update: a patch added or changed is held as it now is, one removed is
    /// dropped. Other beliefs are ignored.
    pub fn apply(&mut self, update: &Update) {
        match update {
            Update::Add(belief) | Update::Change(belief) => match &belief.content {
                BeliefContent::Patch {
                    location: BeliefLocation::At { at, precision },
                    features,
                    ..
                } => {
                    let held = Held {
                        at: *at,
                        reach: *precision,
                        features: features.clone(),
                    };
                    self.held.insert(belief.id, held);
                }
                BeliefContent::Presence { .. } | BeliefContent::Place(_) => {}
            },
            Update::Remove(id) => {
                self.held.remove(id);
            }
        }
    }

    /// What is held of the patch nearest `at`, of those that reach it.
    ///
    /// Cost: O(n) in n patches held, walked once; asked only when a ping strikes.
    pub fn nearest(&self, at: WorldPosition) -> Option<&[KnownFeature]> {
        self.held
            .values()
            .map(|held| (held.at.distance_to(at), held))
            .filter(|(distance, held)| *distance <= held.reach)
            .min_by(|(a, _), (b, _)| a.metres().total_cmp(&b.metres()))
            .map(|(_, held)| held.features.as_slice())
    }
}
