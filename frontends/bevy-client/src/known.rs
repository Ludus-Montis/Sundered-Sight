//! What the client holds of what the character knows, for the probe, and what a ping reads
//! (spec 0130, 3b.3b; Decisions 0130-1, 0130-5). Read from the beliefs the session sends,
//! never the world.
//!
//! Watched (#153): it picks which reading a point shows, and words it; which kind leads and
//! what is confirmed stay perception's.

use std::{collections::BTreeMap, sync::Arc};

use api::Update;
use bevy::prelude::Resource;
use form::{Feature, sample_spacing};
use quantities::spatial::{WorldDistance, WorldPosition};
use view::{BeliefContent, BeliefId, BeliefLocation, Reading};

use crate::wording::worded;

/// What a ping hit: the kind of belief drawn where it struck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pinged {
    /// The terrain a place is drawn as.
    Surface,
    /// A creature's marker, which a presence is drawn as.
    Creature,
}

/// What a ping that hit `pinged` at `at` says: a surface by the reading `known` holds there,
/// `look` being the features of the palette entry drawn where it struck; a creature as one,
/// until slice 4 makes out more of it.
pub fn reading(pinged: Pinged, at: WorldPosition, known: &Known, look: &[Feature]) -> String {
    match pinged {
        Pinged::Surface => known
            .at(at, look)
            .map_or_else(|| "nothing made out".to_owned(), worded),
        Pinged::Creature => "a creature".to_owned(),
    }
}

/// The readings the client has been sent, by belief id: each patch's, where it is and how far
/// it reaches; each look's; and each stretch's, with its samples.
#[derive(Resource, Default)]
pub struct Known {
    patches: BTreeMap<BeliefId, (WorldPosition, WorldDistance, Reading)>,
    looks: BTreeMap<BeliefId, (Vec<Feature>, Reading)>,
    stretches: BTreeMap<BeliefId, (Arc<[WorldPosition]>, Reading)>,
}

impl Known {
    /// Follows one update: a patch, look or stretch added or changed is held as it now is, one
    /// removed is dropped. Other beliefs are ignored.
    pub fn apply(&mut self, update: &Update) {
        match update {
            Update::Add(belief) | Update::Change(belief) => {
                let id = belief.id;
                match &belief.content {
                    BeliefContent::Patch {
                        location: BeliefLocation::At { at, precision },
                        reading,
                        ..
                    } => {
                        self.patches.insert(id, (*at, *precision, reading.clone()));
                    }
                    BeliefContent::Look { features, reading } => {
                        self.looks.insert(id, (features.clone(), reading.clone()));
                    }
                    BeliefContent::Stretch { samples, reading } => {
                        self.stretches
                            .insert(id, (Arc::clone(samples), reading.clone()));
                    }
                    BeliefContent::Presence { .. } | BeliefContent::Place(_) => {}
                }
            }
            Update::Remove(id) => {
                self.patches.remove(id);
                self.looks.remove(id);
                self.stretches.remove(id);
            }
        }
    }

    /// The reading for a surface struck at `at`, drawn as `look` there (spec 0130, 3b.3b
    /// settled point 5): the nearest patch that reaches it, as far as its own size; else the
    /// stretch with the sample nearest it, within a sample's spacing; else the look.
    ///
    /// Cost: O(p + s + l) over p patches, s stretch samples and l looks held, walked once;
    /// asked only when a ping strikes.
    pub fn at(&self, at: WorldPosition, look: &[Feature]) -> Option<&Reading> {
        let patch = self
            .patches
            .values()
            .map(|(held, reach, reading)| (held.distance_to(at), *reach, reading))
            .filter(|(distance, reach, _)| *distance <= *reach)
            .map(|(distance, _, reading)| (distance.metres(), reading))
            .fold(None, nearer);
        let stretch = || {
            let spacing = sample_spacing().metres();
            self.stretches
                .values()
                .flat_map(|(samples, reading)| {
                    samples
                        .iter()
                        .map(move |sample| (sample.distance_to(at).metres(), reading))
                })
                .filter(|(distance, _)| *distance <= spacing)
                .fold(None, nearer)
        };
        let seen = || {
            let mut looks = self.looks.values();
            looks.find(|(features, _)| !look.is_empty() && features == look)
        };
        patch
            .or_else(stretch)
            .map(|(_, reading)| reading)
            .or_else(|| seen().map(|(_, reading)| reading))
    }
}

/// The nearer of what was `found` so far and `next`, each a distance in metres and a
/// reading; the one found first on a tie.
fn nearer<'a>(
    found: Option<(f64, &'a Reading)>,
    next: (f64, &'a Reading),
) -> Option<(f64, &'a Reading)> {
    match found {
        Some((held, _)) if held <= next.0 => found,
        _ => Some(next),
    }
}
