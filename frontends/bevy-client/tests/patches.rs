//! Spec 0130, 3b.2 R9: the client words patches, finds them, and reads what a Q ping hits
//! (`specs/0130-the-stone-thats-soft.md`, Decision 0130-3).
//!
//! Written before the implementation. The client holds the patches it is sent, by
//! belief id, and the probe reads the nearest within 0.5 m of where it points. A patch is
//! worded by how its hardness is known (felt, by touch) and the middle of its bands, as a
//! fraction of the scale: below 0.3 soft, below 0.55 firm, else hard.
//!
//! 3b.3a R17: one wording for whatever is known, by whichever sense ("felt" by touch,
//! "looks" by sight). Every axis is worded: roughness smooth or rough, coarseness fine or
//! coarse, slipperiness grippy or slick, by whether its middle is below or above 0.5, and left
//! out at exactly 0.5. An untouched surface reads its look, as known by sight; a patch is
//! looked for as far as its own size (#146).
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use std::num::NonZeroU16;

use api::Update;
use bevy_client::{Patches, Pinged, reading, worded};
use form::{Bands, Feature, SenseKind};
use quantities::spatial::{WorldCoordinate, WorldDistance, WorldPosition};
use view::{Belief, BeliefContent, BeliefId, BeliefLocation, KnownFeature};

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let c = |m| WorldCoordinate::from_metres(m).expect("a coordinate");
    WorldPosition::new(c(x), c(y), c(z))
}

/// A hardness felt as bands `from` up to `to` of `of`.
fn band(from: u16, to: u16, of: u16) -> Vec<KnownFeature> {
    let of = NonZeroU16::new(of).expect("a count");
    vec![KnownFeature {
        feature: Feature::Hardness(Bands::new(from, to, of).expect("bands within their count")),
        by: SenseKind::Touch,
    }]
}

fn patch(id: u64, place: WorldPosition, features: Vec<KnownFeature>) -> Belief {
    patch_of_size(id, place, features, 0.5)
}

/// A patch `size` metres round.
fn patch_of_size(id: u64, place: WorldPosition, features: Vec<KnownFeature>, size: f64) -> Belief {
    Belief {
        id: BeliefId::new(id),
        content: BeliefContent::Patch {
            location: BeliefLocation::At {
                at: place,
                precision: WorldDistance::from_metres(size).expect("a distance"),
            },
            features,
            stood_out: false,
        },
    }
}

fn holding(updates: &[Update]) -> Patches {
    let mut patches = Patches::default();
    for update in updates {
        patches.apply(update);
    }
    patches
}

#[test]
fn the_reading_follows_the_band_and_the_sense() {
    assert_eq!(worded(&band(0, 1, 4)), "felt soft", "a middle of 0.125");
    assert_eq!(worded(&band(0, 2, 4)), "felt soft", "a middle of 0.25");
    assert_eq!(
        worded(&band(2, 4, 10)),
        "felt firm",
        "a middle of 0.3 is firm"
    );
    assert_eq!(worded(&band(1, 3, 4)), "felt firm", "a middle of 0.5");
    assert_eq!(
        worded(&band(5, 6, 10)),
        "felt hard",
        "a middle of 0.55 is hard"
    );
    assert_eq!(worded(&band(2, 3, 4)), "felt hard");
    assert_eq!(worded(&band(3, 4, 4)), "felt hard");
    assert_eq!(worded(&[]), "nothing made out");
}

#[test]
fn the_nearest_patch_is_found() {
    let patches = holding(&[
        Update::Add(patch(1, at(0.0, 0.0, 0.0), band(0, 1, 4))),
        Update::Add(patch(2, at(1.0, 0.0, 0.0), band(2, 3, 4))),
    ]);

    assert_eq!(
        patches.nearest(at(0.25, 0.0, 0.0)),
        Some(band(0, 1, 4).as_slice())
    );
    assert_eq!(
        patches.nearest(at(0.75, 0.25, 0.0)),
        Some(band(2, 3, 4).as_slice())
    );
    assert_eq!(
        patches.nearest(at(3.0, 0.0, 0.0)),
        None,
        "none within 0.5 m"
    );
}

#[test]
fn patches_follow_updates() {
    let presence = Belief {
        id: BeliefId::new(3),
        content: BeliefContent::Presence {
            location: BeliefLocation::At {
                at: at(0.0, 0.0, 0.0),
                precision: WorldDistance::ZERO,
            },
        },
    };
    let mut patches = holding(&[
        Update::Add(patch(1, at(0.0, 0.0, 0.0), band(0, 1, 4))),
        Update::Add(presence),
    ]);
    assert_eq!(
        patches.nearest(at(0.0, 0.0, 0.0)),
        Some(band(0, 1, 4).as_slice()),
        "a presence is not a patch"
    );

    patches.apply(&Update::Change(patch(1, at(0.0, 0.0, 0.0), band(2, 3, 4))));
    assert_eq!(
        patches.nearest(at(0.0, 0.0, 0.0)),
        Some(band(2, 3, 4).as_slice())
    );

    patches.apply(&Update::Remove(BeliefId::new(1)));
    assert_eq!(patches.nearest(at(0.0, 0.0, 0.0)), None);
}

/// Bands `from` up to `to` of 4.
fn of_four(from: u16, to: u16) -> Bands {
    Bands::new(from, to, NonZeroU16::new(4).expect("4 is not zero")).expect("bands within 4")
}

/// Each feature, known `by` a sense.
fn known(features: &[Feature], by: SenseKind) -> Vec<KnownFeature> {
    features
        .iter()
        .map(|&feature| KnownFeature { feature, by })
        .collect()
}

/// Each feature, known by touch.
fn known_by_touch(features: &[Feature]) -> Vec<KnownFeature> {
    known(features, SenseKind::Touch)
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

#[test]
fn a_ping_reads_what_it_hit() {
    let patches = holding(&[Update::Add(patch(1, at(0.0, 0.0, 0.0), band(0, 1, 4)))]);

    assert_eq!(
        reading(Pinged::Surface, at(0.25, 0.0, 0.0), &patches, &grey_stone()),
        "felt soft",
        "a surface reads as its nearest patch"
    );
    assert_eq!(
        reading(Pinged::Surface, at(3.0, 0.0, 0.0), &patches, &grey_stone()),
        "looks hard, rough, fine, grippy",
        "a surface with no patch near reads its look"
    );
    assert_eq!(
        reading(Pinged::Surface, at(3.0, 0.0, 0.0), &patches, &[]),
        "nothing made out",
        "nor a look"
    );
    assert_eq!(
        reading(Pinged::Creature, at(0.0, 0.0, 0.0), &patches, &grey_stone()),
        "a creature",
        "a creature reads as one, whatever patch is near"
    );
}

#[test]
fn the_reading_words_every_axis() {
    assert_eq!(
        worded(&known_by_touch(&[
            Feature::Hardness(of_four(0, 1)),
            Feature::Roughness(of_four(1, 2)),
            Feature::Coarseness(of_four(0, 1)),
            Feature::Slipperiness(of_four(1, 2)),
        ])),
        "felt soft, smooth, fine, grippy",
        "chalk, as the character feels it"
    );
    assert_eq!(
        worded(&known_by_touch(&[
            Feature::Hardness(of_four(3, 4)),
            Feature::Roughness(of_four(2, 3)),
            Feature::Coarseness(of_four(3, 4)),
            Feature::Slipperiness(of_four(2, 4)),
        ])),
        "felt hard, rough, coarse, slick"
    );
    assert_eq!(
        worded(&known_by_touch(&[
            Feature::Hardness(of_four(0, 1)),
            Feature::Roughness(of_four(1, 3)),
        ])),
        "felt soft",
        "an axis blurred across its middle, 0.5, is left out"
    );
    assert_eq!(
        worded(&known(&grey_stone(), SenseKind::Sight)),
        "looks hard, rough, fine, grippy",
        "what sight made out is worded the same, as a look, its colour unworded"
    );
}

#[test]
fn a_patch_is_found_as_far_as_its_size() {
    let patches = holding(&[
        Update::Add(patch_of_size(1, at(0.0, 0.0, 0.0), band(0, 1, 4), 1.0)),
        Update::Add(patch_of_size(2, at(5.0, 0.0, 0.0), band(2, 3, 4), 0.25)),
    ]);

    assert_eq!(
        patches.nearest(at(0.8, 0.0, 0.0)),
        Some(band(0, 1, 4).as_slice()),
        "a patch 1 m round reaches 0.8 m"
    );
    assert_eq!(
        patches.nearest(at(5.4, 0.0, 0.0)),
        None,
        "one 0.25 m round doesn't reach 0.4 m"
    );
}
