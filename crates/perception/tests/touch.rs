//! Spec 0130, 3b.2 R6: perception keeps what touch felt as patches, each feature known by touch
//! (`specs/0130-the-stone-thats-soft.md`, Decision 0130-3). 3b.3a R15: patches are found by
//! terrain region, 4 m a side, so a patch across a region's edge is still near (#146).
//!
//! Written before the implementation. Observations are built by hand, as touch would make
//! them: exact, of one observer, each made by the feet or the body. A contact is the same
//! patch as one the same part felt when within 0.5 m of it and felt the same. A new patch
//! stands out when it feels different from the nearest patch the same part felt, or, while
//! that part has felt nothing, from the nearest of any part; the very first stands out.
//! Positions are exactly representable, so they are compared exactly.
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail the test on invalid fixtures, or on a belief of the wrong kind"
)]

use std::num::NonZeroU16;

use form::{Bands, Feature, Property};
use observation::{ContactPart, Noticed, Observation, ObserverId, PerceivedPosition, SenseKind};
use perception::Perception;
use quantities::{
    spatial::{WorldCoordinate, WorldDistance, WorldPosition},
    time::{SimDuration, SimTime},
};
use view::{BeliefContent, BeliefLocation};

use ContactPart::{Body, Underfoot};

/// How far a patch reaches: a contact within it, felt the same, is that patch.
const PATCH: f64 = 0.5;

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let coordinate =
        |metres| WorldCoordinate::from_metres(metres).expect("test value is a coordinate");
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

/// Band 0 of 4, as soil and chalk feel to the character.
fn soft() -> Vec<Feature> {
    band(0)
}

/// Band 2 of 4, as rock feels.
fn hard() -> Vec<Feature> {
    band(2)
}

fn band(index: u16) -> Vec<Feature> {
    let four = NonZeroU16::new(4).expect("4 is not zero");
    vec![Feature::Banded(
        Property::Hardness,
        Bands::new(index, index + 1, four).expect("test band is within 4"),
    )]
}

/// Touch's report, on `tick`, of a contact by `part` at `place` that felt like `features`.
fn touched(
    part: ContactPart,
    place: WorldPosition,
    features: Vec<Feature>,
    tick: u64,
) -> Observation {
    Observation {
        observer: ObserverId::new(0),
        sense: SenseKind::Touch,
        when: SimTime::START + SimDuration::from_ticks(tick),
        noticed: Noticed::Contact {
            part,
            position: PerceivedPosition::At {
                at: place,
                precision: WorldDistance::ZERO,
            },
            features,
        },
    }
}

/// Every patch held, in the order formed: where, how it felt, and whether it stood out. Each of
/// its features is known by touch alone, since no place is seen (3b.3b R21).
fn patches(perception: &Perception) -> Vec<(WorldPosition, Vec<Feature>, bool)> {
    perception
        .beliefs()
        .map(|belief| match belief.content {
            BeliefContent::Patch {
                location: BeliefLocation::At { at, precision },
                reading,
                stood_out,
            } => {
                let features = reading.features;
                assert!(
                    features.iter().all(|known| known.by == [SenseKind::Touch]),
                    "known by touch alone: {features:?}"
                );
                assert_eq!(
                    reading.guess, None,
                    "with no place seen, no kind is guessed"
                );
                let made_out = features.iter().map(|known| known.feature).collect();
                assert_eq!(
                    precision,
                    WorldDistance::from_metres(PATCH).expect("test value is a distance"),
                    "a patch is held within its size"
                );
                (at, made_out, stood_out)
            }
            other => panic!("expected a patch, got {other:?}"),
        })
        .collect()
}

/// A perception that has believed each contact in turn, a tick apart.
fn after(contacts: Vec<(ContactPart, WorldPosition, Vec<Feature>)>) -> Perception {
    let mut perception = Perception::new();
    for (tick, (part, place, features)) in (1..).zip(contacts) {
        perception.believe(&touched(part, place, features, tick));
    }
    perception
}

#[test]
fn a_first_contact_is_a_patch_that_stands_out() {
    let perception = after(vec![(Underfoot, at(0.0, 0.0, 0.0), soft())]);

    assert_eq!(
        patches(&perception),
        vec![(at(0.0, 0.0, 0.0), soft(), true)]
    );
}

#[test]
fn a_contact_near_a_patch_felt_the_same_changes_nothing() {
    let perception = after(vec![
        (Underfoot, at(0.0, 0.0, 0.0), soft()),
        (Underfoot, at(0.0, 0.0, 0.0), soft()),
        (Underfoot, at(0.25, 0.0, 0.0), soft()),
        (Underfoot, at(0.0, 0.25, -0.25), soft()),
    ]);

    assert_eq!(
        patches(&perception),
        vec![(at(0.0, 0.0, 0.0), soft(), true)],
        "the first patch stays as it was"
    );
}

#[test]
fn a_contact_farther_off_is_a_new_patch() {
    let perception = after(vec![
        (Underfoot, at(0.0, 0.0, 0.0), soft()),
        (Underfoot, at(1.0, 0.0, 0.0), soft()),
        (Underfoot, at(2.0, 0.0, 0.0), soft()),
    ]);

    assert_eq!(
        patches(&perception),
        vec![
            (at(0.0, 0.0, 0.0), soft(), true),
            (at(1.0, 0.0, 0.0), soft(), false),
            (at(2.0, 0.0, 0.0), soft(), false),
        ],
        "felt like their nearest, so they don't stand out"
    );
}

#[test]
fn a_new_patch_stands_out_when_it_feels_different() {
    let perception = after(vec![
        (Underfoot, at(0.0, 0.0, 0.0), soft()),
        (Underfoot, at(3.0, 0.0, 0.0), hard()),
        // A soft patch exists, but the nearest is the hard one.
        (Underfoot, at(2.25, 0.0, 0.0), soft()),
        (Underfoot, at(1.0, 0.0, 0.0), soft()),
    ]);

    assert_eq!(
        patches(&perception),
        vec![
            (at(0.0, 0.0, 0.0), soft(), true),
            (at(3.0, 0.0, 0.0), hard(), true),
            (at(2.25, 0.0, 0.0), soft(), true),
            (at(1.0, 0.0, 0.0), soft(), false),
        ]
    );
}

#[test]
fn a_nearby_contact_felt_differently_stands_out() {
    let perception = after(vec![
        (Underfoot, at(0.0, 0.0, 0.0), soft()),
        (Underfoot, at(0.25, 0.0, 0.0), hard()),
    ]);

    assert_eq!(
        patches(&perception),
        vec![
            (at(0.0, 0.0, 0.0), soft(), true),
            (at(0.25, 0.0, 0.0), hard(), true),
        ]
    );
}

#[test]
fn a_patch_is_compared_with_its_own_part() {
    let perception = after(vec![
        (Underfoot, at(0.0, 0.0, 0.0), soft()),
        (Body, at(1.0, 0.0, 0.75), hard()),
        // Nearest of any part is the hard wall, but the nearest the feet felt is soft.
        (Underfoot, at(1.0, 0.0, 0.0), soft()),
        // Nearest of any part is the soft floor, but the nearest the body felt is hard.
        (Body, at(2.0, 0.0, 0.25), soft()),
    ]);

    assert_eq!(
        patches(&perception),
        vec![
            (at(0.0, 0.0, 0.0), soft(), true),
            (at(1.0, 0.0, 0.75), hard(), true),
            (at(1.0, 0.0, 0.0), soft(), false),
            (at(2.0, 0.0, 0.25), soft(), true),
        ]
    );
}

#[test]
fn a_parts_first_contact_is_compared_with_any() {
    let like_the_floor = after(vec![
        (Underfoot, at(0.0, 0.0, 0.0), soft()),
        (Body, at(1.0, 0.0, 1.0), soft()),
    ]);
    assert_eq!(
        patches(&like_the_floor),
        vec![
            (at(0.0, 0.0, 0.0), soft(), true),
            (at(1.0, 0.0, 1.0), soft(), false),
        ],
        "the body's first wall feels like the floor"
    );

    let harder = after(vec![
        (Underfoot, at(0.0, 0.0, 0.0), soft()),
        (Body, at(1.0, 0.0, 1.0), hard()),
    ]);
    assert_eq!(
        patches(&harder),
        vec![
            (at(0.0, 0.0, 0.0), soft(), true),
            (at(1.0, 0.0, 1.0), hard(), true),
        ],
        "the body's first wall feels harder than the floor"
    );
}

// 3b.3a R15: patches are kept by region, and found across a region's edge (#146).

#[test]
fn a_patch_across_a_region_edge_is_near() {
    // Region (0, 0, 0) ends at x = 4 m; these lie 0.3 m apart, either side of it.
    let perception = after(vec![
        (Underfoot, at(3.85, 1.0, 0.0), soft()),
        (Underfoot, at(4.15, 1.0, 0.0), soft()),
    ]);
    assert_eq!(
        patches(&perception),
        vec![(at(3.85, 1.0, 0.0), soft(), true)],
        "the same patch, felt the same"
    );

    // Farther than a patch, but its nearest still lies across the edge: felt the same, it
    // doesn't stand out.
    let perception = after(vec![
        (Underfoot, at(3.75, 1.0, 0.0), soft()),
        (Underfoot, at(4.5, 1.0, 0.0), soft()),
        (Body, at(4.5, 1.0, 0.75), hard()),
    ]);
    assert_eq!(
        patches(&perception),
        vec![
            (at(3.75, 1.0, 0.0), soft(), true),
            (at(4.5, 1.0, 0.0), soft(), false),
            (at(4.5, 1.0, 0.75), hard(), true),
        ]
    );
}
