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

/// The readings the client has been sent, by belief id: each patch's, with where it is and
/// how far it reaches; each look's, with its features; each stretch's, with its samples.
#[derive(Resource, Default)]
pub struct Known {
    held: BTreeMap<BeliefId, Held>,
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
    Stretch {
        samples: Arc<[WorldPosition]>,
        reading: Reading,
    },
}

impl Known {
    /// Follows one update: a patch, look or stretch added or changed is held as it now is, one
    /// removed is dropped. Other beliefs are ignored.
    pub fn apply(&mut self, update: &Update) {
        match update {
            Update::Add(belief) | Update::Change(belief) => {
                if let Some(held) = Held::of(&belief.content) {
                    self.held.insert(belief.id, held);
                }
            }
            Update::Remove(id) => {
                self.held.remove(id);
            }
        }
    }

    /// The reading for a surface struck at `at`, drawn as `look` there (spec 0130, 3b.3b
    /// settled point 5): the nearest patch that reaches it, as far as its own size; else the
    /// stretch with the sample nearest it, within a sample's spacing; else the look.
    ///
    /// Cost: O(n + s) over n beliefs held and s stretch samples, walked at most three times;
    /// asked only when a ping strikes.
    pub fn at(&self, at: WorldPosition, look: &[Feature]) -> Option<&Reading> {
        let spacing = sample_spacing().metres();
        let patch = self.held.values().filter_map(|held| match held {
            Held::Patch {
                at: held,
                reach,
                reading,
            } => {
                let distance = held.distance_to(at);
                (distance <= *reach).then_some((distance.metres(), reading))
            }
            Held::Look { .. } | Held::Stretch { .. } => None,
        });
        let stretch = || {
            self.held
                .values()
                .filter_map(|held| match held {
                    Held::Stretch { samples, reading } => Some((samples, reading)),
                    Held::Patch { .. } | Held::Look { .. } => None,
                })
                .flat_map(|(samples, reading)| {
                    samples
                        .iter()
                        .map(move |sample| (sample.distance_to(at).metres(), reading))
                })
                .filter(|(distance, _)| *distance <= spacing)
                .fold(None, nearer)
        };
        let seen = || {
            self.held.values().find_map(|held| match held {
                Held::Look { features, reading } if !look.is_empty() && features == look => {
                    Some(reading)
                }
                Held::Patch { .. } | Held::Look { .. } | Held::Stretch { .. } => None,
            })
        };
        patch
            .fold(None, nearer)
            .or_else(stretch)
            .map(|(_, reading)| reading)
            .or_else(seen)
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
            BeliefContent::Stretch { samples, reading } => Some(Held::Stretch {
                samples: Arc::clone(samples),
                reading: reading.clone(),
            }),
            BeliefContent::Presence { .. } | BeliefContent::Place(_) => None,
        }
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
