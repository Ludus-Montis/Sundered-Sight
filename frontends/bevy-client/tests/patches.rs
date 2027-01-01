//! Spec 0130, 3b.2 R9 and 3b.3a R17: the client finds what a Q ping hits; 3b.3b R27: it lays
//! out the reading perception sent for it (`specs/0130-the-stone-thats-soft.md`, Decisions
//! 0130-3, 0130-5).
//!
//! Written before the implementation. The client holds the patches and looks it is sent, by
//! belief id. A ping on a surface reads the patch that reaches it, as far as its own size, else
//! the look whose features equal what was drawn there (Decision 0130-9: no stretches). Where no
//! later sense disputes the first sense's guess, the ping is the kind alone: "stone", and by
//! sight its colour named from OKLab, "light grey stone" (Decision 0130-13). Where a later sense found another kind, both are told
//! with their verbs, on lines of their own: "looks like stone", then "felt soft and smooth"
//! (Decisions 0130-7, 0130-10 to 0130-12). A named kind is worded by its name; an unnamed one
//! by what set it apart and the named kind it is grouped under ("soft, smooth rock"), else by
//! what set it apart ("soft and smooth"). With no guess, the first line is what was made out,
//! under each sense's verb ("looks hard, rough, fine and grippy"). Words are joined by commas
//! and a last "and". Each axis is
//! worded by the middle of its bands: hardness soft, firm or hard (below 0.3, below 0.55,
//! else); roughness smooth or rough, coarseness fine or coarse, slipperiness grippy or slick,
//! by whether the middle is below or above 0.5, and left out at exactly 0.5.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use std::{collections::BTreeMap, num::NonZeroU16};

use api::Update;
use bevy_client::{Known, Pinged, reading, worded};
use form::{Bands, Feature, Property, SenseKind};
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
        Feature::Banded(Property::Hardness, of_four(2, 3)),
        Feature::Banded(Property::Roughness, of_four(2, 3)),
        Feature::Banded(Property::Coarseness, of_four(1, 2)),
        Feature::Banded(Property::Slipperiness, of_four(0, 1)),
    ]
}

/// Chalk as touch feels it: soft, smooth, fine, grippy (a little slicker than stone, still
/// below the middle).
fn chalk() -> Vec<Feature> {
    vec![
        Feature::Banded(Property::Hardness, of_four(0, 1)),
        Feature::Banded(Property::Roughness, of_four(1, 2)),
        Feature::Banded(Property::Coarseness, of_four(0, 1)),
        Feature::Banded(Property::Slipperiness, of_four(1, 2)),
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

/// Grey stone's look, nothing felt on it: stone by sight.
fn look_reading() -> Reading {
    Reading {
        broader: Some(named(1, "rock")),
        guess: seen(named(2, "stone")),
        found: BTreeMap::new(),
        others: Vec::new(),
        features: known(&grey_stone(), &[Sight]),
    }
}

/// The chalk's patch: stone by sight, felt as the soft stuff; looks and feels differ on every
/// axis.
fn chalk_reading() -> Reading {
    let mut features = known(&grey_stone()[..1], &[Sight]);
    for (seen, felt) in grey_stone().into_iter().skip(1).zip(chalk()) {
        features.extend(known(&[seen], &[Sight]));
        features.extend(known(&[felt], &[Touch]));
    }
    Reading {
        broader: Some(named(1, "rock")),
        guess: seen(named(2, "stone")),
        found: found_by(Touch, soft_stuff()),
        others: Vec::new(),
        features,
    }
}

/// A look once the chalk was felt on it: stone by sight, felt as the soft stuff (Decision
/// 0130-10).
fn felt_reading() -> Reading {
    Reading {
        found: found_by(Touch, soft_stuff()),
        ..look_reading()
    }
}

/// A look felt as it looked: stone by sight, and touch found stone.
fn confirmed_reading() -> Reading {
    Reading {
        found: found_by(Touch, named(2, "stone")),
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

/// `kind`, guessed by sight.
fn seen(kind: KnownKind) -> Option<Guess> {
    Some(Guess { kind, by: Sight })
}

/// `kind`, found by `sense` (Decision 0169-2: one finding per sense).
fn found_by(sense: SenseKind, kind: KnownKind) -> BTreeMap<SenseKind, KnownKind> {
    BTreeMap::from([(sense, kind)])
}

/// `kind`, guessed by touch.
fn felt(kind: KnownKind) -> Option<Guess> {
    Some(Guess { kind, by: Touch })
}

fn holding(updates: &[Update]) -> Known {
    let mut known = Known::default();
    for update in updates {
        known.apply(update);
    }
    known
}

const LOOK: &str = "light grey stone";
const FELT: &str = "looks like light grey stone\nfelt soft and smooth";

#[test]
fn a_reading_is_worded_in_parts() {
    assert_eq!(worded(&look_reading()), LOOK);
    assert_eq!(
        worded(&chalk_reading()),
        FELT,
        "what is seen, then what was felt"
    );
    assert_eq!(worded(&felt_reading()), FELT);
    assert_eq!(
        worded(&confirmed_reading()),
        LOOK,
        "a later sense that agrees isn't told"
    );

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
        found: BTreeMap::new(),
    };
    assert_eq!(
        worded(&unknown),
        "looks light grey, hard, rough, fine and grippy",
        "with no guess, what was made out"
    );

    let two = Reading {
        broader: None,
        guess: None,
        others: vec![named(2, "stone"), named(3, "slate")],
        features: Vec::new(),
        found: BTreeMap::new(),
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
        found: BTreeMap::new(),
    };
    assert_eq!(worded(&nothing), "nothing made out");

    let ungrouped = Reading {
        broader: None,
        guess: seen(soft_stuff()),
        ..look_reading()
    };
    assert_eq!(
        worded(&ungrouped),
        "soft, smooth and light grey",
        "an unnamed kind under no named kind is described"
    );

    let felt_unguessed = Reading {
        guess: None,
        ..felt_reading()
    };
    assert_eq!(
        worded(&felt_unguessed),
        "looks light grey, hard, rough, fine and grippy\nfelt soft and smooth",
        "with no guess, what was made out, then what was felt"
    );

    let under_unnamed = Reading {
        broader: Some(KnownKind {
            id: KindId::new(7),
            name: None,
            apart: Vec::new(),
        }),
        guess: seen(soft_stuff()),
        ..look_reading()
    };
    assert_eq!(
        worded(&under_unnamed),
        "soft, smooth and light grey",
        "nor under an unnamed one"
    );

    let mixed = Reading {
        broader: None,
        guess: None,
        others: Vec::new(),
        features: chalk_reading().features,
        found: BTreeMap::new(),
    };
    assert_eq!(
        worded(&mixed),
        "looks light grey and hard, feels soft, looks rough, feels smooth, looks fine, feels \
         fine, looks grippy, feels grippy",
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
            found: BTreeMap::new(),
        })
    };
    let hardness = |from, to, of| felt(&[Feature::Banded(Property::Hardness, bands(from, to, of))]);
    let tail = |words: &str| words.to_owned();
    assert_eq!(hardness(0, 2, 4), tail("feels soft"), "a middle of 0.25");
    assert_eq!(hardness(2, 4, 10), tail("feels firm"), "a middle of 0.3");
    assert_eq!(hardness(5, 6, 10), tail("feels hard"), "a middle of 0.55");
    assert_eq!(
        felt(&[
            Feature::Banded(Property::Hardness, of_four(3, 4)),
            Feature::Banded(Property::Roughness, of_four(2, 3)),
            Feature::Banded(Property::Coarseness, of_four(3, 4)),
            Feature::Banded(Property::Slipperiness, of_four(2, 4)),
        ]),
        tail("feels hard, rough, coarse and slick")
    );
    assert_eq!(
        felt(&[
            Feature::Banded(Property::Hardness, of_four(0, 1)),
            Feature::Banded(Property::Roughness, of_four(1, 3)),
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
    ]);
    let ping = |x: f64, look: &[Feature]| reading(Pinged::Surface, at(x, 1.9, 1.0), &known, look);

    assert_eq!(ping(0.25, &grey_stone()), FELT, "the patch that reaches it");
    assert_eq!(ping(-3.0, &grey_stone()), LOOK, "else its look");
    assert_eq!(ping(-3.0, &[]), "nothing made out", "nor a look");
    assert_eq!(
        reading(Pinged::Creature, at(0.0, 2.0, 1.0), &known, &[]),
        "a creature",
        "a creature made out as nothing reads as one, whatever patch is near"
    );
    assert_eq!(
        reading(Pinged::Creature, at(0.0, 2.0, 1.0), &known, &grey_stone()),
        LOOK,
        "one made out reads as its look, never as a patch near it (Decision 0169-3)"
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

    assert_eq!(ping(0.8), FELT, "a patch 1 m round reaches 0.8 m");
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
            features: Vec::new(),
            own_body: None,
        },
    };
    let mut known = holding(&[
        Update::Add(look(1, grey_stone(), look_reading())),
        Update::Add(patch(2, at(0.0, 0.0, 0.0), chalk_reading(), 0.5)),
        Update::Add(presence),
    ]);
    let ping = |known: &Known| reading(Pinged::Surface, at(0.0, 0.0, 0.0), known, &grey_stone());
    assert_eq!(ping(&known), FELT, "a presence is not a patch");

    known.apply(&Update::Change(patch(
        2,
        at(0.0, 0.0, 0.0),
        confirmed_reading(),
        0.5,
    )));
    assert_eq!(ping(&known), LOOK);

    known.apply(&Update::Remove(BeliefId::new(2)));
    assert_eq!(ping(&known), LOOK);

    known.apply(&Update::Change(look(1, grey_stone(), felt_reading())));
    assert_eq!(ping(&known), FELT, "the look, felt since");
}

// Decision 0130-13: a look's colour is named from OKLab, and words come in English order:
// physical qualities, then colour, then the kind.

/// A reading of a look in `srgb`, hard and rough to sight, guessed `guess`.
fn coloured(srgb: [u8; 3], guess: Option<Guess>) -> Reading {
    let mut features = grey_stone();
    features[0] = Feature::Colour(form::PerceivedColour::from_srgb(srgb));
    Reading {
        broader: Some(named(1, "rock")),
        guess,
        others: Vec::new(),
        features: known(&features, &[Sight]),
        found: BTreeMap::new(),
    }
}

#[test]
fn a_looks_colour_is_worded() {
    let stone = || seen(named(2, "stone"));
    let named_in = |srgb| worded(&coloured(srgb, stone()));
    assert_eq!(named_in([0xec, 0xeb, 0xe4]), "white stone", "chalk");
    assert_eq!(
        named_in([0xc7, 0xc7, 0xbd]),
        "light grey stone",
        "grey stone"
    );
    assert_eq!(named_in([0x30, 0x2e, 0x2a]), "dark grey stone");
    assert_eq!(named_in([0x10, 0x10, 0x10]), "black stone");
    assert_eq!(
        named_in([0x9e, 0x6b, 0x3d]),
        "brown stone",
        "earth's colour"
    );
    assert_eq!(named_in([0xd0, 0x80, 0x30]), "orange stone");
    assert_eq!(named_in([0x6a, 0x99, 0x55]), "green stone");
    assert_eq!(named_in([0x30, 0x50, 0xb0]), "blue stone");
    assert_eq!(named_in([0xb0, 0x30, 0x30]), "red stone");
    assert_eq!(
        worded(&coloured([0xec, 0xeb, 0xe4], seen(soft_stuff()))),
        "soft, smooth white rock",
        "qualities, then colour, then the kind"
    );
    let felt = Reading {
        found: found_by(Touch, soft_stuff()),
        ..coloured([0xec, 0xeb, 0xe4], stone())
    };
    assert_eq!(
        worded(&felt),
        "looks like white stone\nfelt soft and smooth",
        "touch doesn't make out colour"
    );
    assert_eq!(
        worded(&coloured([0xec, 0xeb, 0xe4], None)),
        "looks white, hard, rough, fine and grippy"
    );
}

// Decision 0130-11: a later sense is told only when it differs.

#[test]
fn a_later_sense_is_told_only_when_it_differs() {
    let touched_first = Reading {
        guess: felt(named(2, "stone")),
        found: BTreeMap::new(),
        ..look_reading()
    };
    assert_eq!(worded(&touched_first), "stone", "first felt, in the dark");

    let seen_alike = Reading {
        found: found_by(Sight, named(2, "stone")),
        ..touched_first.clone()
    };
    assert_eq!(worded(&seen_alike), "stone", "seen as it felt");

    let seen_otherwise = Reading {
        found: found_by(Sight, soft_stuff()),
        ..touched_first
    };
    assert_eq!(
        worded(&seen_otherwise),
        "feels like stone\nlooked soft and smooth"
    );

    assert_eq!(worded(&confirmed_reading()), LOOK, "felt as it looked");
    assert_eq!(worded(&felt_reading()), FELT, "felt otherwise");
}
