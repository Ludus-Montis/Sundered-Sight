//! Spec 0130, 3b.2 R9: the client words patches, finds them, and reads what a Q ping hits
//! (`specs/0130-the-stone-thats-soft.md`, Decision 0130-3).
//!
//! Written before the implementation. The client holds the patches it is sent, by
//! belief id, and the probe reads the nearest within 0.5 m of where it points. A patch is
//! worded by how its hardness is known (felt, by touch) and the middle of its bands, as a
//! fraction of the scale: below 0.3 soft, below 0.55 firm, else hard.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use std::num::NonZeroU16;

use api::Update;
use bevy_client::{Patches, Pinged, patch_reading, reading};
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
    Belief {
        id: BeliefId::new(id),
        content: BeliefContent::Patch {
            location: BeliefLocation::At {
                at: place,
                precision: WorldDistance::from_metres(0.5).expect("a distance"),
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
    assert_eq!(
        patch_reading(&band(0, 1, 4)),
        "felt soft",
        "a middle of 0.125"
    );
    assert_eq!(
        patch_reading(&band(0, 2, 4)),
        "felt soft",
        "a middle of 0.25"
    );
    assert_eq!(
        patch_reading(&band(2, 4, 10)),
        "felt firm",
        "a middle of 0.3 is firm"
    );
    assert_eq!(
        patch_reading(&band(1, 3, 4)),
        "felt firm",
        "a middle of 0.5"
    );
    assert_eq!(
        patch_reading(&band(5, 6, 10)),
        "felt hard",
        "a middle of 0.55 is hard"
    );
    assert_eq!(patch_reading(&band(2, 3, 4)), "felt hard");
    assert_eq!(patch_reading(&band(3, 4, 4)), "felt hard");
    assert_eq!(patch_reading(&[]), "felt nothing");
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

#[test]
fn a_ping_reads_what_it_hit() {
    let patches = holding(&[Update::Add(patch(1, at(0.0, 0.0, 0.0), band(0, 1, 4)))]);

    assert_eq!(
        reading(Pinged::Surface, at(0.25, 0.0, 0.0), &patches),
        "felt soft",
        "a surface reads as its nearest patch"
    );
    assert_eq!(
        reading(Pinged::Surface, at(3.0, 0.0, 0.0), &patches),
        "not touched",
        "a surface with no patch near"
    );
    assert_eq!(
        reading(Pinged::Creature, at(0.0, 0.0, 0.0), &patches),
        "a creature",
        "a creature reads as one, whatever patch is near"
    );
}
