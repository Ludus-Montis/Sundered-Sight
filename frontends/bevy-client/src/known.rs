//! What the client holds of what the character knows, for the probe: what a ping reads (spec
//! 0130, 3b.3b; Decisions 0130-1, 0130-5, 0130-10). Read from the beliefs the session sends,
//! never the world.
//!
//! Watched (#153): it picks which reading a point shows, and words it; which kind leads and
//! what is confirmed stay perception's.

use std::collections::{BTreeMap, BTreeSet};

use api::Update;
use bevy::prelude::Resource;
use form::{Feature, RegionIndex};
use quantities::spatial::{WorldBounds, WorldCoordinate, WorldDistance, WorldPosition};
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

/// What a ping that hit `pinged` at `at` says, `look` being what was made out where it struck:
/// a surface by the reading `known` holds there, `look` its palette entry; a creature by its
/// look's reading, never a patch near it (Decision 0169-3), or as "a creature" while nothing
/// is made out of it.
pub fn reading(pinged: Pinged, at: WorldPosition, known: &Known, look: &[Feature]) -> String {
    match pinged {
        Pinged::Surface => known
            .at(at, look)
            .map_or_else(|| "nothing made out".to_owned(), worded),
        Pinged::Creature => known
            .of_look(look)
            .map_or_else(|| "a creature".to_owned(), worded),
    }
}

/// The readings the client has been sent, by belief id: each patch's, with where it is and
/// how far it reaches; each look's, with its features. Patches are indexed by the regions they
/// reach and looks kept apart, so a ping finds what is near it without walking every patch.
#[derive(Resource, Default)]
pub struct Known {
    held: BTreeMap<BeliefId, Held>,
    patches_in: BTreeMap<RegionIndex, BTreeSet<BeliefId>>,
    looks: BTreeSet<BeliefId>,
    /// What was made out of each presence, by belief id: what a ping on one reads through its
    /// look (Decision 0169-3).
    presences: BTreeMap<BeliefId, Vec<Feature>>,
}

/// One belief's reading, and what a ping finds it by.
enum Held {
    Patch {
        at: WorldPosition,
        reach: WorldDistance,
        reading: Reading,
    },
    Look {
        features: Vec<Feature>,
        reading: Reading,
    },
}

impl Known {
    /// Follows one update: a patch or look added or changed is held as it now is, one removed
    /// is dropped; other beliefs are ignored.
    ///
    /// Cost: O(r log n) for the r regions a patch reaches, a handful, to index it; a
    /// presence's update clones its f features into `presences`, O(f + log n), each time it is
    /// sent.
    pub fn apply(&mut self, update: &Update) {
        self.follow_presence(update);
        let (id, now) = match update {
            Update::Add(belief) | Update::Change(belief) => (belief.id, Held::of(&belief.content)),
            Update::Remove(id) => (*id, None),
            Update::Development(_) | Update::Pose { .. } => return,
        };
        let was = self.held.remove(&id);
        if let Some(was) = &was {
            self.unindex(id, was);
        }
        if let Some(now) = &now {
            self.index(id, now);
        }
        if let Some(now) = now {
            self.held.insert(id, now);
        }
    }

    /// The reading for a surface struck at `at`, drawn as `look` there (spec 0130, 3b.3b
    /// settled point 5): the nearest patch that reaches it, as far as its own size; else the
    /// look (Decision 0130-9).
    ///
    /// Cost: O((k + l) log n) over the k patches reaching `at`'s region and the l looks held,
    /// a few each; once per ping.
    pub fn at(&self, at: WorldPosition, look: &[Feature]) -> Option<&Reading> {
        let patch = self
            .patches_in
            .get(&RegionIndex::containing(at))
            .into_iter()
            .flatten()
            .filter_map(|id| match self.held.get(id) {
                Some(Held::Patch {
                    at: held,
                    reach,
                    reading,
                }) => {
                    let distance = held.distance_to(at);
                    (distance <= *reach).then_some((distance.metres(), reading))
                }
                Some(Held::Look { .. }) | None => None,
            });
        patch
            .fold(None, nearer)
            .map(|(_, reading)| reading)
            .or_else(|| self.of_look(look))
    }

    /// The reading of the look made out as `look`, if one is held; `None` for nothing made out.
    ///
    /// Cost: O(l log n) over the l looks held, a few.
    pub fn of_look(&self, look: &[Feature]) -> Option<&Reading> {
        self.looks.iter().find_map(|id| match self.held.get(id) {
            Some(Held::Look { features, reading }) if !look.is_empty() && features == look => {
                Some(reading)
            }
            Some(Held::Patch { .. } | Held::Look { .. }) | None => None,
        })
    }

    /// What was made out of presence `id`: nothing for one not held, or made out as nothing.
    pub fn presence_look(&self, id: BeliefId) -> &[Feature] {
        self.presences.get(&id).map_or(&[], Vec::as_slice)
    }

    /// Follows `update` for presences: one added or changed holds what was made out of it; one
    /// removed, or a belief that isn't a presence, holds nothing.
    fn follow_presence(&mut self, update: &Update) {
        match update {
            Update::Add(belief) | Update::Change(belief) => match &belief.content {
                BeliefContent::Presence { features, .. } => {
                    self.presences.insert(belief.id, features.clone());
                }
                BeliefContent::Place(_)
                | BeliefContent::Patch { .. }
                | BeliefContent::Look { .. } => {
                    self.presences.remove(&belief.id);
                }
            },
            Update::Remove(id) => {
                self.presences.remove(id);
            }
            Update::Development(_) | Update::Pose { .. } => {}
        }
    }

    /// Indexes `held` as belief `id`: a patch under each region it reaches, a look among the
    /// looks.
    fn index(&mut self, id: BeliefId, held: &Held) {
        match held {
            Held::Patch { at, reach, .. } => {
                for region in regions_within(*at, *reach) {
                    self.patches_in.entry(region).or_default().insert(id);
                }
            }
            Held::Look { .. } => {
                self.looks.insert(id);
            }
        }
    }

    /// Takes belief `id`, held as `held`, out of the indexes.
    fn unindex(&mut self, id: BeliefId, held: &Held) {
        match held {
            Held::Patch { at, reach, .. } => {
                for region in regions_within(*at, *reach) {
                    if let Some(ids) = self.patches_in.get_mut(&region) {
                        ids.remove(&id);
                    }
                }
            }
            Held::Look { .. } => {
                self.looks.remove(&id);
            }
        }
    }
}

impl Held {
    /// What is held of a belief with `content`; `None` for a presence or a place.
    fn of(content: &BeliefContent) -> Option<Held> {
        match content {
            BeliefContent::Patch {
                location: BeliefLocation::At { at, precision },
                reading,
                ..
            } => Some(Held::Patch {
                at: *at,
                reach: *precision,
                reading: reading.clone(),
            }),
            BeliefContent::Look { features, reading } => Some(Held::Look {
                features: features.clone(),
                reading: reading.clone(),
            }),
            BeliefContent::Presence { .. } | BeliefContent::Place(_) => None,
        }
    }
}

/// The regions holding any point within `distance` of `at`, along each axis.
fn regions_within(at: WorldPosition, distance: WorldDistance) -> Vec<RegionIndex> {
    let shifted = |by: f64| {
        let axis = |c: WorldCoordinate| WorldCoordinate::from_metres(c.metres() + by).unwrap_or(c);
        WorldPosition::new(axis(at.x), axis(at.y), axis(at.z))
    };
    let reach = distance.metres();
    WorldBounds::new(shifted(-reach), shifted(reach))
        .map_or_else(|_| vec![RegionIndex::containing(at)], RegionIndex::covering)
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
