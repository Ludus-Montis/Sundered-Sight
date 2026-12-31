//! Spec 0130, 3b.2 R9 and 3b.3a R17: the client finds what a Q ping hits; 3b.3b R27: it lays
//! out the reading perception sent for it (`specs/0130-the-stone-thats-soft.md`, Decisions
//! 0130-3, 0130-5).
//!
//! Written before the implementation. The client holds the patches, looks and stretches it
//! is sent, by belief id. A ping on a surface reads the patch that reaches it, as far as its
//! own size, else the stretch with a sample within a sample's spacing (0.25 m) of it, else the
//! look whose features equal what was drawn there. The ping asserts the guess and nothing else
//! (Decision 0130-7): "looks like" it by sight or by what was felt nearby, "feels like" it by
//! touch; a named kind by its name, an unnamed one by what set it apart and the named kind it
//! is grouped under ("soft, smooth rock"), else described ("feels soft and smooth"); with no
//! guess, what was made out ("looks hard, rough, fine and grippy"). Words are joined by commas
//! and a last "and". Each axis
//! is worded by the middle of its bands: hardness soft, firm or hard (below 0.3, below 0.55,
//! else); roughness smooth or rough, coarseness fine or coarse, slipperiness grippy or slick,
//! by whether the middle is below or above 0.5, and left out at exactly 0.5.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use std::num::NonZeroU16;

use api::Update;
use bevy_client::{Known, Pinged, reading, worded};
use form::{Bands, Feature, SenseKind};
use quantities::spatial::{WorldCoordinate, WorldDistance, WorldPosition};
use view::{
    Belief, BeliefContent, BeliefId, BeliefLocation, Guess, KindId, KnownFeature, KnownKind,
    Reading,
};

use SenseKind::{Sight, Touch};

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let c = |m| WorldCoordinate::from_metres(m).expect("a coordinate");
    WorldPosition::new(c(x), c(y), c(z))
}

/// Bands `from` up to `to` of `of`.
fn bands(from: u16, to: u16, of: u16) -> Bands {
    let of = NonZeroU16::new(of).expect("a count");
    Bands::new(from, to, of).expect("bands within their count")
}

fn of_four(from: u16, to: u16) -> Bands {
    bands(from, to, 4)
}

/// Each feature, known by the senses `by`.
fn known(features: &[Feature], by: &[SenseKind]) -> Vec<KnownFeature> {
    features
        .iter()
        .map(|&feature| KnownFeature {
            feature,
            by: by.to_vec(),
        })
        .collect()
}

/// Grey stone's look at 4 bands: its colour, then hard, rough, fine and grippy.
fn grey_stone() -> Vec<Feature> {
    vec![
        Feature::Colour(form::PerceivedColour::from_srgb([0xc7, 0xc7, 0xbd])),
        Feature::Hardness(of_four(2, 3)),
        Feature::Roughness(of_four(2, 3)),
        Feature::Coarseness(of_four(1, 2)),
        Feature::Slipperiness(of_four(0, 1)),
    ]
}

/// Chalk as touch feels it: soft, smooth, fine, grippy (a little slicker than stone, still
/// below the middle).
fn chalk() -> Vec<Feature> {
    vec![
        Feature::Hardness(of_four(0, 1)),
        Feature::Roughness(of_four(1, 2)),
        Feature::Coarseness(of_four(0, 1)),
        Feature::Slipperiness(of_four(1, 2)),
    ]
}

fn named(id: u64, name: &str) -> KnownKind {
    KnownKind {
        id: KindId::new(id),
        name: Some(name.to_owned()),
        apart: Vec::new(),
    }
}

/// The kind chalk taught: unnamed, set apart by soft and smooth.
fn soft_stuff() -> KnownKind {
    KnownKind {
        id: KindId::new(9),
        name: None,
        apart: chalk().into_iter().take(2).collect(),
    }
}

fn guess(kind: KnownKind, by: SenseKind, nearby: bool) -> Option<Guess> {
    Some(Guess { kind, by, nearby })
}

/// Grey stone's look, after the chalk: stone by sight, could be the soft stuff.
fn look_reading() -> Reading {
    Reading {
        broader: Some(named(1, "rock")),
        guess: guess(named(2, "stone"), Sight, false),
        others: vec![soft_stuff()],
        features: known(&grey_stone(), &[Sight]),
        substance: grey_stone()[1..].to_vec(),
    }
}

/// The chalk's patch: the soft stuff by touch; looks and feels differ on every axis.
fn chalk_reading() -> Reading {
    let mut features = known(&grey_stone()[..1], &[Sight]);
    for (seen, felt) in grey_stone().into_iter().skip(1).zip(chalk()) {
        features.extend(known(&[seen], &[Sight]));
        features.extend(known(&[felt], &[Touch]));
    }
    Reading {
        broader: Some(named(1, "rock")),
        guess: guess(soft_stuff(), Touch, false),
        others: vec![named(2, "stone")],
        features,
        substance: chalk(),
    }
}

/// Rock beside the chalk: the soft stuff by what was felt nearby.
fn nearby_reading() -> Reading {
    Reading {
        guess: guess(soft_stuff(), Touch, true),
        others: vec![named(2, "stone")],
        substance: chalk(),
        ..look_reading()
    }
}

fn patch(id: u64, place: WorldPosition, reading: Reading, size: f64) -> Belief {
    Belief {
        id: BeliefId::new(id),
        content: BeliefContent::Patch {
            location: BeliefLocation::At {
                at: place,
                precision: WorldDistance::from_metres(size).expect("a distance"),
            },
            reading,
            stood_out: false,
        },
    }
}

fn look(id: u64, features: Vec<Feature>, reading: Reading) -> Belief {
    Belief {
        id: BeliefId::new(id),
        content: BeliefContent::Look { features, reading },
    }
}

fn stretch(id: u64, samples: Vec<WorldPosition>, reading: Reading) -> Belief {
    Belief {
        id: BeliefId::new(id),
        content: BeliefContent::Stretch {
            samples: samples.into(),
            reading,
        },
    }
}

fn holding(updates: &[Update]) -> Known {
    let mut known = Known::default();
    for update in updates {
        known.apply(update);
    }
    known
}

const LOOK: &str = "looks like stone";
const CHALK: &str = "feels like soft, smooth rock";
const NEARBY: &str = "looks like soft, smooth rock";

#[test]
fn a_reading_is_worded_in_parts() {
    assert_eq!(worded(&look_reading()), LOOK);
    assert_eq!(worded(&chalk_reading()), CHALK);
    assert_eq!(worded(&nearby_reading()), NEARBY);

    let confirmed = Reading {
        guess: None,
        others: Vec::new(),
        features: known(&grey_stone()[1..3], &[Sight, Touch]),
        ..look_reading()
    };
    assert_eq!(
        worded(&confirmed),
        "looks and feels hard and rough",
        "senses that agree are worded together"
    );

    let unknown = Reading {
        broader: None,
        guess: None,
        others: Vec::new(),
        features: known(&grey_stone(), &[Sight]),
        substance: Vec::new(),
    };
    assert_eq!(
        worded(&unknown),
        "looks hard, rough, fine and grippy",
        "with no guess, what was made out"
    );

    let two = Reading {
        broader: None,
        guess: None,
        others: vec![named(2, "stone"), named(3, "slate")],
        features: Vec::new(),
        substance: Vec::new(),
    };
    assert_eq!(
        worded(&two),
        "nothing made out",
        "what else it could be is never worded"
    );

    let nothing = Reading {
        broader: None,
        guess: None,
        others: Vec::new(),
        features: Vec::new(),
        substance: Vec::new(),
    };
    assert_eq!(worded(&nothing), "nothing made out");

    let ungrouped = Reading {
        broader: None,
        guess: guess(soft_stuff(), Touch, false),
        ..chalk_reading()
    };
    assert_eq!(
        worded(&ungrouped),
        "feels soft and smooth",
        "an unnamed kind under no named kind is described"
    );

    let under_unnamed = Reading {
        broader: Some(KnownKind {
            id: KindId::new(7),
            name: None,
            apart: Vec::new(),
        }),
        ..nearby_reading()
    };
    assert_eq!(
        worded(&under_unnamed),
        "looks soft and smooth",
        "nor under an unnamed one"
    );

    let mixed = Reading {
        broader: None,
        guess: None,
        others: Vec::new(),
        features: chalk_reading().features,
        substance: Vec::new(),
    };
    assert_eq!(
        worded(&mixed),
        "looks hard, feels soft, looks rough, feels smooth, looks fine, feels fine, looks \
         grippy, feels grippy",
        "each run of one sense's features under its own verb"
    );
}

#[test]
fn each_axis_is_worded_by_its_middle() {
    let felt = |features: &[Feature]| {
        worded(&Reading {
            broader: None,
            guess: None,
            others: Vec::new(),
            features: known(features, &[Touch]),
            substance: Vec::new(),
        })
    };
    let hardness = |from, to, of| felt(&[Feature::Hardness(bands(from, to, of))]);
    let tail = |words: &str| words.to_owned();
    assert_eq!(hardness(0, 2, 4), tail("feels soft"), "a middle of 0.25");
    assert_eq!(hardness(2, 4, 10), tail("feels firm"), "a middle of 0.3");
    assert_eq!(hardness(5, 6, 10), tail("feels hard"), "a middle of 0.55");
    assert_eq!(
        felt(&[
            Feature::Hardness(of_four(3, 4)),
            Feature::Roughness(of_four(2, 3)),
            Feature::Coarseness(of_four(3, 4)),
            Feature::Slipperiness(of_four(2, 4)),
        ]),
        tail("feels hard, rough, coarse and slick")
    );
    assert_eq!(
        felt(&[
            Feature::Hardness(of_four(0, 1)),
            Feature::Roughness(of_four(1, 3)),
        ]),
        tail("feels soft"),
        "an axis blurred across its middle, 0.5, is left out"
    );
}

#[test]
fn a_ping_reads_what_it_hit() {
    let known = holding(&[
        Update::Add(look(1, grey_stone(), look_reading())),
        Update::Add(patch(2, at(0.0, 2.0, 1.0), chalk_reading(), 0.5)),
        Update::Add(stretch(
            3,
            vec![at(-1.0, 2.0, 1.0), at(-1.25, 2.0, 1.0)],
            nearby_reading(),
        )),
    ]);
    let ping = |x: f64, look: &[Feature]| reading(Pinged::Surface, at(x, 1.9, 1.0), &known, look);

    assert_eq!(
        ping(0.25, &grey_stone()),
        CHALK,
        "the patch that reaches it"
    );
    assert_eq!(ping(-1.0, &grey_stone()), NEARBY, "else its stretch");
    assert_eq!(ping(-3.0, &grey_stone()), LOOK, "else its look");
    assert_eq!(ping(-3.0, &[]), "nothing made out", "nor a look");
    assert_eq!(
        reading(Pinged::Creature, at(0.0, 2.0, 1.0), &known, &grey_stone()),
        "a creature",
        "a creature reads as one, whatever patch is near"
    );
}

#[test]
fn a_patch_is_found_as_far_as_its_size() {
    let known = holding(&[
        Update::Add(look(1, grey_stone(), look_reading())),
        Update::Add(patch(2, at(0.0, 0.0, 0.0), chalk_reading(), 1.0)),
        Update::Add(patch(3, at(5.0, 0.0, 0.0), chalk_reading(), 0.25)),
    ]);
    let ping = |x| reading(Pinged::Surface, at(x, 0.0, 0.0), &known, &grey_stone());

    assert_eq!(ping(0.8), CHALK, "a patch 1 m round reaches 0.8 m");
    assert_eq!(ping(5.4), LOOK, "one 0.25 m round doesn't reach 0.4 m");
}

#[test]
fn what_is_known_follows_updates() {
    let presence = Belief {
        id: BeliefId::new(4),
        content: BeliefContent::Presence {
            location: BeliefLocation::At {
                at: at(0.0, 0.0, 0.0),
                precision: WorldDistance::ZERO,
            },
        },
    };
    let mut known = holding(&[
        Update::Add(look(1, grey_stone(), look_reading())),
        Update::Add(patch(2, at(0.0, 0.0, 0.0), chalk_reading(), 0.5)),
        Update::Add(presence),
    ]);
    let ping = |known: &Known| reading(Pinged::Surface, at(0.0, 0.0, 0.0), known, &grey_stone());
    assert_eq!(ping(&known), CHALK, "a presence is not a patch");

    known.apply(&Update::Change(patch(
        2,
        at(0.0, 0.0, 0.0),
        nearby_reading(),
        0.5,
    )));
    assert_eq!(ping(&known), NEARBY);

    known.apply(&Update::Remove(BeliefId::new(2)));
    assert_eq!(ping(&known), LOOK);

    let mut learned = look_reading();
    learned.others.clear();
    known.apply(&Update::Change(look(1, grey_stone(), learned)));
    assert_eq!(ping(&known), "looks like stone");
}

// Decision 0130-8: a look's lightness is worded when well off the middle: "white" at an OKLab
// lightness of 0.9 or more, "dark" at 0.4 or less.

/// A reading of a look in `srgb`, hard and rough to sight, guessed `guess`.
fn coloured(srgb: [u8; 3], guess: Option<Guess>) -> Reading {
    let mut features = grey_stone();
    features[0] = Feature::Colour(form::PerceivedColour::from_srgb(srgb));
    Reading {
        broader: Some(named(1, "rock")),
        guess,
        others: Vec::new(),
        features: known(&features, &[Sight]),
        substance: Vec::new(),
    }
}

#[test]
fn a_looks_lightness_is_worded() {
    let stone = || guess(named(2, "stone"), Sight, false);
    assert_eq!(
        worded(&coloured([0xec, 0xeb, 0xe4], stone())),
        "looks like white stone"
    );
    assert_eq!(
        worded(&coloured([0xc7, 0xc7, 0xbd], stone())),
        "looks like stone"
    );
    assert_eq!(
        worded(&coloured([0x30, 0x2e, 0x2a], stone())),
        "looks like dark stone"
    );
    assert_eq!(
        worded(&coloured(
            [0xec, 0xeb, 0xe4],
            guess(soft_stuff(), Touch, true)
        )),
        "looks like white, soft, smooth rock",
        "by what was felt nearby, still as it looks"
    );
    assert_eq!(
        worded(&coloured(
            [0xec, 0xeb, 0xe4],
            guess(soft_stuff(), Touch, false)
        )),
        "feels like soft, smooth rock",
        "touch doesn't make out colour"
    );
    assert_eq!(
        worded(&coloured([0xec, 0xeb, 0xe4], None)),
        "looks white, hard, rough, fine and grippy"
    );
}
