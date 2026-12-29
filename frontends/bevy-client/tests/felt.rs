//! Spec 0130, 3b.2 R9: the client words felt patches and finds them for the probe
//! (`specs/0130-the-stone-thats-soft.md`, Decision 0130-3).
//!
//! Written before the implementation. The client holds the felt patches it is sent, by
//! belief id, and the probe reads the nearest within 0.5 m of where it points. A patch is
//! worded by its hardness band's middle: below 3 soft, below 5.5 firm, else hard.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use api::Update;
use bevy_client::{FeltPatches, felt_reading};
use form::{Feature, FeltHardness};
use quantities::spatial::{WorldCoordinate, WorldDistance, WorldPosition};
use view::{Belief, BeliefContent, BeliefId, BeliefLocation};

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let c = |m| WorldCoordinate::from_metres(m).expect("a coordinate");
    WorldPosition::new(c(x), c(y), c(z))
}

fn band(from: f64, to: f64) -> Vec<Feature> {
    vec![Feature::Hardness(
        FeltHardness::between(from, to).expect("a band"),
    )]
}

fn patch(id: u64, place: WorldPosition, felt: Vec<Feature>) -> Belief {
    Belief {
        id: BeliefId::new(id),
        content: BeliefContent::FeltPatch {
            location: BeliefLocation::At {
                at: place,
                precision: WorldDistance::from_metres(0.5).expect("a distance"),
            },
            felt,
            stood_out: false,
        },
    }
}

fn holding(updates: &[Update]) -> FeltPatches {
    let mut patches = FeltPatches::default();
    for update in updates {
        patches.apply(update);
    }
    patches
}

#[test]
fn felt_reading_follows_the_band() {
    assert_eq!(felt_reading(&band(0.0, 4.0)), "felt soft");
    assert_eq!(
        felt_reading(&band(2.0, 4.0)),
        "felt firm",
        "a middle of 3 is firm"
    );
    assert_eq!(felt_reading(&band(0.0, 8.0)), "felt firm");
    assert_eq!(felt_reading(&band(4.0, 8.0)), "felt hard");
    assert_eq!(felt_reading(&band(8.0, 10.0)), "felt hard");
    assert_eq!(felt_reading(&[]), "felt nothing");
}

#[test]
fn the_nearest_patch_is_found() {
    let patches = holding(&[
        Update::Add(patch(1, at(0.0, 0.0, 0.0), band(0.0, 4.0))),
        Update::Add(patch(2, at(1.0, 0.0, 0.0), band(4.0, 8.0))),
    ]);

    assert_eq!(
        patches.nearest(at(0.25, 0.0, 0.0)),
        Some(band(0.0, 4.0).as_slice())
    );
    assert_eq!(
        patches.nearest(at(0.75, 0.25, 0.0)),
        Some(band(4.0, 8.0).as_slice())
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
        Update::Add(patch(1, at(0.0, 0.0, 0.0), band(0.0, 4.0))),
        Update::Add(presence),
    ]);
    assert_eq!(
        patches.nearest(at(0.0, 0.0, 0.0)),
        Some(band(0.0, 4.0).as_slice()),
        "a presence is not a patch"
    );

    patches.apply(&Update::Change(patch(1, at(0.0, 0.0, 0.0), band(4.0, 8.0))));
    assert_eq!(
        patches.nearest(at(0.0, 0.0, 0.0)),
        Some(band(4.0, 8.0).as_slice())
    );

    patches.apply(&Update::Remove(BeliefId::new(1)));
    assert_eq!(patches.nearest(at(0.0, 0.0, 0.0)), None);
}
