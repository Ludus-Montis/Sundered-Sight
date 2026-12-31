//! What the kinds and touched looks tests share: the character's starting kinds, looks and feels
//! at acuity 4, a wall seen by sight, and touches on it (spec 0130, 3b.3b).
//!
//! The wall fills y above 1.875 m, so no sample lies on its face: the samples at y = 2 m are
//! its surface, solid with open air beside them at y = 1.75 m. A contact on the face at
//! y = 1.875 m is 0.125 m from the surface sample behind it.
#![allow(
    dead_code,
    reason = "each test file uses some of the fixtures, not all"
)]
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail the test on invalid fixtures, or on a belief of the wrong kind"
)]

use std::{num::NonZeroU16, sync::Arc};

use form::{
    Bands, Feature, Palette, PerceivedColour, PlaceForm, Property, RegionIndex, SampledVolume,
    VolumeSample,
};
use observation::{ContactPart, Noticed, Observation, ObserverId, PerceivedPosition, SenseKind};
use perception::{Knowledge, Perception, Range, TaughtKind};
use quantities::{
    spatial::{SurfaceDistance, WorldCoordinate, WorldDistance, WorldPosition},
    time::{SimDuration, SimTime},
};
use view::{BeliefContent, BeliefLocation, KnownFeature, KnownKind, Reading};

/// Where the wall's face lies, and where its surface samples do.
pub const FACE: f64 = 1.875;
pub const SURFACE: f64 = 2.0;

pub fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let coordinate =
        |metres| WorldCoordinate::from_metres(metres).expect("test value is a coordinate");
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

/// A point on the wall's face.
pub fn on_face(x: f64, z: f64) -> WorldPosition {
    at(x, FACE, z)
}

/// The wall's surface sample at `x`, `z`.
pub fn surface(x: f64, z: f64) -> WorldPosition {
    at(x, SURFACE, z)
}

/// Bands `from` to `to` of 4.
pub fn of_four(from: u16, to: u16) -> Bands {
    let four = NonZeroU16::new(4).expect("4 is not zero");
    Bands::new(from, to, four).expect("test bands are within 4")
}

/// Bands `from` to `to` of 8.
pub fn of_eight(from: u16, to: u16) -> Bands {
    let eight = NonZeroU16::new(8).expect("8 is not zero");
    Bands::new(from, to, eight).expect("test bands are within 8")
}

/// Grey stone as sight makes it out: hard, rough, fine, grippy.
pub fn grey() -> Vec<Feature> {
    vec![
        Feature::Colour(PerceivedColour::from_srgb([0xc7, 0xc7, 0xbd])),
        Feature::Banded(Property::Hardness, of_four(2, 3)),
        Feature::Banded(Property::Roughness, of_four(2, 3)),
        Feature::Banded(Property::Coarseness, of_four(1, 2)),
        Feature::Banded(Property::Slipperiness, of_four(0, 1)),
    ]
}

/// Earth as sight makes it out: soft, rough, coarse, grippy.
pub fn brown() -> Vec<Feature> {
    vec![
        Feature::Colour(PerceivedColour::from_srgb([0x9e, 0x6b, 0x3d])),
        Feature::Banded(Property::Hardness, of_four(0, 1)),
        Feature::Banded(Property::Roughness, of_four(2, 3)),
        Feature::Banded(Property::Coarseness, of_four(2, 3)),
        Feature::Banded(Property::Slipperiness, of_four(0, 1)),
    ]
}

/// Rock as touch feels it: as grey stone looks.
pub fn felt_rock() -> Vec<Feature> {
    grey().into_iter().skip(1).collect()
}

/// Chalk as touch feels it: soft, smooth, fine, a little slick.
pub fn felt_chalk() -> Vec<Feature> {
    vec![
        Feature::Banded(Property::Hardness, of_four(0, 1)),
        Feature::Banded(Property::Roughness, of_four(1, 2)),
        Feature::Banded(Property::Coarseness, of_four(0, 1)),
        Feature::Banded(Property::Slipperiness, of_four(1, 2)),
    ]
}

pub fn range(from: f64, to: f64) -> Range {
    Range::new(from, to).expect("test range rises within the scale")
}

pub fn taught(label: &str, kind_of: Option<&str>, ranges: Vec<(Property, Range)>) -> TaughtKind {
    TaughtKind {
        label: label.to_owned(),
        name: label.to_owned(),
        kind_of: kind_of.map(str::to_owned),
        ranges,
        by_sense: Vec::new(),
    }
}

/// Rock: a category, so it states no range; it spans stone and whatever is learned under it
/// (Decision 0169-4).
pub fn rock() -> TaughtKind {
    taught("rock", None, Vec::new())
}

/// Stone, a kind of rock: hardness 5 to 10, rough. As the content gives it, in fractions.
pub fn stone() -> TaughtKind {
    taught(
        "stone",
        Some("rock"),
        vec![
            (Property::Hardness, range(0.5, 1.0)),
            (Property::Roughness, range(0.5, 1.0)),
        ],
    )
}

/// Earth: hardness 0 to 2.5, coarse.
pub fn earth() -> TaughtKind {
    taught(
        "earth",
        None,
        vec![
            (Property::Hardness, range(0.0, 0.25)),
            (Property::Coarseness, range(0.5, 1.0)),
        ],
    )
}

/// The debug background's kinds: rock, stone under it, and earth.
pub fn background() -> Knowledge {
    Knowledge::new(vec![rock(), stone(), earth()]).expect("the background's kinds are knowable")
}

/// What a wall's sample is made out as.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Made {
    Air,
    Grey,
    Brown,
}

/// Region (`x`, 0, 0) of a wall filling y above [`FACE`], each solid sample made out as
/// `made` says by its position; `Air` in the wall is a slot of open air.
pub fn wall(x: i64, made: impl Fn(f64, f64, f64) -> Made) -> Arc<SampledVolume> {
    let mut palette = Palette::new();
    let grey_entry = palette.entry_for(&grey()).expect("room in the palette");
    let brown_entry = palette.entry_for(&brown()).expect("room in the palette");
    let nothing = palette.entry_for(&[]).expect("nothing made out");
    let distance = |metres| SurfaceDistance::from_metres(metres).expect("finite");
    let mut samples = Vec::new();
    let origin = |index: usize| -0.5 + 0.25 * f64::from(u32::try_from(index).expect("small"));
    for i in 0..20 {
        for j in 0..20 {
            for k in 0..20 {
                #[expect(clippy::cast_precision_loss, reason = "small region indices")]
                let px = 4.0 * x as f64 + origin(i);
                let (py, pz) = (origin(j), origin(k));
                let solid = py > FACE;
                let sample = match (solid, made(px, py, pz)) {
                    (false, _) | (true, Made::Air) => VolumeSample {
                        distance: distance(0.125),
                        entry: nothing,
                    },
                    (true, Made::Grey) => VolumeSample {
                        distance: distance(-0.125),
                        entry: grey_entry,
                    },
                    (true, Made::Brown) => VolumeSample {
                        distance: distance(-0.125),
                        entry: brown_entry,
                    },
                };
                samples.push(sample);
            }
        }
    }
    let region = RegionIndex { x, y: 0, z: 0 };
    Arc::new(SampledVolume::new(region, samples, palette).expect("every sample"))
}

/// A wall of grey stone throughout region (`x`, 0, 0).
pub fn grey_wall(x: i64) -> Arc<SampledVolume> {
    wall(x, |_, _, _| Made::Grey)
}

fn when(tick: u64) -> SimTime {
    SimTime::START + SimDuration::from_ticks(tick)
}

/// Sight's report, on `tick`, of `volume`.
pub fn seen(volume: &Arc<SampledVolume>, tick: u64) -> Observation {
    Observation {
        observer: ObserverId::new(0),
        sense: SenseKind::Sight,
        when: when(tick),
        noticed: Noticed::Place(PlaceForm::Region(Arc::clone(volume))),
    }
}

/// Touch's report, on `tick`, of the body meeting `place`, felt as `features`.
/// Presence `number` seen at `place`, made out as `features`.
pub fn seen_presence(
    number: u64,
    place: WorldPosition,
    features: Vec<Feature>,
    tick: u64,
) -> Observation {
    Observation {
        observer: ObserverId::new(0),
        sense: SenseKind::Sight,
        when: when(tick),
        noticed: Noticed::Presence {
            number: observation::PresenceNumber::new(number),
            position: PerceivedPosition::At {
                at: place,
                precision: WorldDistance::ZERO,
            },
            features,
        },
    }
}

/// What every presence held was made out as, in the order formed.
pub fn presences(perception: &Perception) -> Vec<Vec<Feature>> {
    perception
        .beliefs()
        .filter_map(|belief| match belief.content {
            BeliefContent::Presence { features, .. } => Some(features),
            _ => None,
        })
        .collect()
}

pub fn touched(place: WorldPosition, features: Vec<Feature>, tick: u64) -> Observation {
    Observation {
        observer: ObserverId::new(0),
        sense: SenseKind::Touch,
        when: when(tick),
        noticed: Noticed::Contact {
            part: ContactPart::Body,
            position: PerceivedPosition::At {
                at: place,
                precision: WorldDistance::ZERO,
            },
            features,
        },
    }
}

/// A perception knowing `knowledge` that has believed each observation in turn.
pub fn after(knowledge: Knowledge, observations: &[Observation]) -> Perception {
    let mut perception = Perception::knowing(knowledge);
    for observation in observations {
        perception.believe(observation);
    }
    perception
}

/// Every look held, in the order formed: its features and its reading.
pub fn looks(perception: &Perception) -> Vec<(Vec<Feature>, Reading)> {
    perception
        .beliefs()
        .filter_map(|belief| match belief.content {
            BeliefContent::Look { features, reading } => Some((features, reading)),
            _ => None,
        })
        .collect()
}

/// The reading of the one look held with `features`.
pub fn look_reading(perception: &Perception, features: &[Feature]) -> Reading {
    let mut found = looks(perception)
        .into_iter()
        .filter(|(held, _)| held == features);
    let (_, reading) = found.next().expect("the look is held");
    assert!(found.next().is_none(), "the look is held once");
    reading
}

/// Every patch held, in the order formed: where, its reading, and whether it stood out.
pub fn patches(perception: &Perception) -> Vec<(WorldPosition, Reading, bool)> {
    perception
        .beliefs()
        .filter_map(|belief| match belief.content {
            BeliefContent::Patch {
                location: BeliefLocation::At { at, .. },
                reading,
                stood_out,
            } => Some((at, reading, stood_out)),
            _ => None,
        })
        .collect()
}

/// Hardness and roughness: what chalk was felt as that stone doesn't allow, which sets the kind
/// it teaches apart.
pub fn soft_and_smooth() -> Vec<Feature> {
    vec![
        Feature::Banded(Property::Hardness, of_four(0, 1)),
        Feature::Banded(Property::Roughness, of_four(1, 2)),
    ]
}

/// The kind `reading` is guessed as, by its first sense.
pub fn guessed(reading: &Reading) -> Option<&KnownKind> {
    reading.guess.as_ref().map(|guess| &guess.kind)
}

/// The kind the one later sense found `reading` to be, if any (Decision 0169-2: one finding
/// per sense; these fixtures have one later sense).
pub fn found(reading: &Reading) -> Option<&KnownKind> {
    assert!(
        reading.found.len() <= 1,
        "one later sense: {:?}",
        reading.found
    );
    reading.found.values().next()
}

/// `features`, each known by `by` alone.
pub fn known_by(features: &[Feature], by: SenseKind) -> Vec<KnownFeature> {
    features
        .iter()
        .map(|&feature| KnownFeature {
            feature,
            by: vec![by],
        })
        .collect()
}

/// A kind's name and what set it apart, without its id: what a test can know of it.
pub fn described(kind: &KnownKind) -> (Option<&str>, &[Feature]) {
    (kind.name.as_deref(), kind.apart.as_slice())
}

/// The name of the kind `kind` is, panicking on an unnamed one.
pub fn name(kind: &KnownKind) -> &str {
    kind.name
        .as_deref()
        .unwrap_or_else(|| panic!("{kind:?} is unnamed"))
}
