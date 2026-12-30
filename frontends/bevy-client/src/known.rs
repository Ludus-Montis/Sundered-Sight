//! What the client holds of what the character knows, for the probe and the pattern: what a
//! ping reads, and what each face is drawn by (spec 0130, 3b.3b and 3b.3c; Decisions 0130-1,
//! 0130-5). Read from the beliefs the session sends, never the world.
//!
//! Watched (#153): it picks which reading a point shows, and words it; which kind leads and
//! what is confirmed stay perception's.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use api::Update;
use bevy::prelude::Resource;
use form::{Feature, RegionIndex, sample_spacing};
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
/// how far it reaches; each look's, with its features; each stretch's, with its samples, and
/// the stretches with samples in each region, so a face finds those near it.
#[derive(Resource, Default)]
pub struct Known {
    held: BTreeMap<BeliefId, Held>,
    stretches_in: BTreeMap<RegionIndex, BTreeSet<BeliefId>>,
}

/// What a change to what is known touches, for the faces drawn by it (spec 0130, 3b.3c
/// settled point 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Touched {
    /// No face is drawn by it: a presence, a place, or a belief not held.
    Nothing,
    /// The faces of these regions: a patch's region and those within its reach, or the
    /// regions of a stretch's samples, before the change and after.
    Regions(BTreeSet<RegionIndex>),
    /// The faces of every region holding this look: one new, gone, or now taken to be
    /// something else.
    Look(Vec<Feature>),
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
    /// removed is dropped; other beliefs are ignored. What the change touches, before and after.
    ///
    /// Cost: a stretch's samples are walked once each way, to index them by region.
    pub fn apply(&mut self, update: &Update) -> Touched {
        let (id, now) = match update {
            Update::Add(belief) | Update::Change(belief) => (belief.id, Held::of(&belief.content)),
            Update::Remove(id) => (*id, None),
        };
        let was = self.held.remove(&id);
        if let Some(Held::Stretch { samples, .. }) = &was {
            for region in regions_of(samples) {
                if let Some(ids) = self.stretches_in.get_mut(&region) {
                    ids.remove(&id);
                }
            }
        }
        if let Some(Held::Stretch { samples, .. }) = &now {
            for region in regions_of(samples) {
                self.stretches_in.entry(region).or_default().insert(id);
            }
        }
        let touched = touched_by(was.as_ref(), now.as_ref());
        if let Some(now) = now {
            self.held.insert(id, now);
        }
        touched
    }

    /// The reading for a surface struck at `at`, drawn as `look` there (spec 0130, 3b.3b
    /// settled point 5): the nearest patch that reaches it, as far as its own size; else the
    /// stretch with the sample nearest it, within a sample's spacing; else the look.
    ///
    /// Cost: O(p + s + l) over p patches and l looks held, and s samples of the stretches in
    /// the regions within a spacing of `at`.
    pub fn at(&self, at: WorldPosition, look: &[Feature]) -> Option<&Reading> {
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
            .or_else(|| self.stretch_at(at))
            .map(|(_, reading)| reading)
            .or_else(seen)
    }

    /// What a face at `at`, drawn as `look`, is taken to be like: the substance of the reading
    /// [`Known::at`] finds there, else `look` itself.
    pub fn substance_at<'a>(&'a self, at: WorldPosition, look: &'a [Feature]) -> &'a [Feature] {
        self.at(at, look)
            .map_or(look, |reading| reading.substance.as_slice())
    }

    /// The stretch with the sample nearest `at`, within a sample's spacing, and how far.
    fn stretch_at(&self, at: WorldPosition) -> Option<(f64, &Reading)> {
        let spacing = sample_spacing().metres();
        let ids = regions_within(at, sample_spacing())
            .into_iter()
            .filter_map(|region| self.stretches_in.get(&region))
            .flatten()
            .collect::<BTreeSet<_>>();
        ids.into_iter()
            .filter_map(|id| match self.held.get(id) {
                Some(Held::Stretch { samples, reading }) => Some((samples, reading)),
                _ => None,
            })
            .flat_map(|(samples, reading)| {
                samples
                    .iter()
                    .map(move |sample| (sample.distance_to(at).metres(), reading))
            })
            .filter(|(distance, _)| *distance <= spacing)
            .fold(None, nearer)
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

    /// The faces it draws: a patch's regions within its reach, a stretch's samples' regions,
    /// or a look's.
    fn touches(&self) -> Touched {
        match self {
            Held::Patch { at, reach, .. } => {
                Touched::Regions(regions_within(*at, *reach).into_iter().collect())
            }
            Held::Stretch { samples, .. } => Touched::Regions(regions_of(samples)),
            Held::Look { features, .. } => Touched::Look(features.clone()),
        }
    }
}

/// What a belief that was `was` and is now `now` touches: both together. A look read again
/// but taken to be the same touches nothing, since every face it draws is drawn as before; one
/// whose substance changes, as magic may swap it one day, touches every face it draws.
fn touched_by(was: Option<&Held>, now: Option<&Held>) -> Touched {
    if let (
        Some(Held::Look { features, reading }),
        Some(Held::Look {
            features: is,
            reading: now,
        }),
    ) = (was, now)
        && features == is
        && reading.substance == now.substance
    {
        return Touched::Nothing;
    }
    match (was.map(Held::touches), now.map(Held::touches)) {
        (Some(Touched::Regions(mut before)), Some(Touched::Regions(after))) => {
            before.extend(after);
            Touched::Regions(before)
        }
        (_, Some(touched)) | (Some(touched), None) => touched,
        (None, None) => Touched::Nothing,
    }
}

/// The regions `samples` lie in.
fn regions_of(samples: &[WorldPosition]) -> BTreeSet<RegionIndex> {
    samples
        .iter()
        .map(|&sample| RegionIndex::containing(sample))
        .collect()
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
