//! Spec 0130, 3b.2 R6: perception keeps what touch felt as felt patches
//! (`specs/0130-the-stone-thats-soft.md`, Decision 0130-3).
//!
//! Written before the implementation. Observations are built by hand, as touch would make
//! them: exact, of one observer. A contact is the same patch as one held when within 0.5 m
//! of it and felt the same; a new patch stands out when it feels different from the nearest
//! patch held, or is the first. Positions are exactly representable, so they are compared
//! exactly.
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail the test on invalid fixtures, or on a belief of the wrong kind"
)]

use form::{Feature, FeltHardness};
use observation::{Noticed, Observation, ObserverId, PerceivedPosition, SenseKind};
use perception::Perception;
use quantities::{
    spatial::{WorldCoordinate, WorldDistance, WorldPosition},
    time::{SimDuration, SimTime},
};
use view::{BeliefContent, BeliefLocation};

/// How far a felt patch reaches: a contact within it, felt the same, is that patch.
const PATCH: f64 = 0.5;

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let coordinate =
        |metres| WorldCoordinate::from_metres(metres).expect("test value is a coordinate");
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn soft() -> Vec<Feature> {
    felt(0.0, 4.0)
}

fn hard() -> Vec<Feature> {
    felt(4.0, 8.0)
}

fn felt(from: f64, to: f64) -> Vec<Feature> {
    vec![Feature::Hardness(
        FeltHardness::between(from, to).expect("test band is on the scale"),
    )]
}

/// Touch's report, on `tick`, of a contact at `place` that felt like `features`.
fn touched(place: WorldPosition, features: Vec<Feature>, tick: u64) -> Observation {
    Observation {
        observer: ObserverId::new(0),
        sense: SenseKind::Touch,
        when: SimTime::START + SimDuration::from_ticks(tick),
        noticed: Noticed::Contact {
            position: PerceivedPosition::At {
                at: place,
                precision: WorldDistance::ZERO,
            },
            features,
        },
    }
}

/// Every felt patch held, in the order formed: where, how it felt, and whether it stood out.
fn patches(perception: &Perception) -> Vec<(WorldPosition, Vec<Feature>, bool)> {
    perception
        .beliefs()
        .map(|belief| match belief.content {
            BeliefContent::FeltPatch {
                location: BeliefLocation::At { at, precision },
                felt,
                stood_out,
            } => {
                assert_eq!(
                    precision,
                    WorldDistance::from_metres(PATCH).expect("test value is a distance"),
                    "a patch is held within its size"
                );
                (at, felt, stood_out)
            }
            other => panic!("expected a felt patch, got {other:?}"),
        })
        .collect()
}

/// A perception that has believed each contact in turn, a tick apart.
fn after(contacts: Vec<(WorldPosition, Vec<Feature>)>) -> Perception {
    let mut perception = Perception::new();
    for (tick, (place, features)) in (1..).zip(contacts) {
        perception.believe(&touched(place, features, tick));
    }
    perception
}

#[test]
fn a_first_contact_is_a_patch_that_stands_out() {
    let perception = after(vec![(at(0.0, 0.0, 0.0), soft())]);

    assert_eq!(
        patches(&perception),
        vec![(at(0.0, 0.0, 0.0), soft(), true)]
    );
}

#[test]
fn a_contact_near_a_patch_felt_the_same_changes_nothing() {
    let perception = after(vec![
        (at(0.0, 0.0, 0.0), soft()),
        (at(0.0, 0.0, 0.0), soft()),
        (at(0.25, 0.0, 0.0), soft()),
        (at(0.0, 0.25, -0.25), soft()),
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
        (at(0.0, 0.0, 0.0), soft()),
        (at(1.0, 0.0, 0.0), soft()),
        (at(1.0, 0.0, 1.0), soft()),
    ]);

    assert_eq!(
        patches(&perception),
        vec![
            (at(0.0, 0.0, 0.0), soft(), true),
            (at(1.0, 0.0, 0.0), soft(), false),
            (at(1.0, 0.0, 1.0), soft(), false),
        ],
        "felt like their nearest, so they don't stand out"
    );
}

#[test]
fn a_new_patch_stands_out_when_it_feels_different() {
    let perception = after(vec![
        (at(0.0, 0.0, 0.0), soft()),
        (at(3.0, 0.0, 0.0), hard()),
        // A soft patch exists, but the nearest is the hard one.
        (at(2.25, 0.0, 0.0), soft()),
        (at(1.0, 0.0, 0.0), soft()),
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
        (at(0.0, 0.0, 0.0), soft()),
        (at(0.25, 0.0, 0.0), hard()),
    ]);

    assert_eq!(
        patches(&perception),
        vec![
            (at(0.0, 0.0, 0.0), soft(), true),
            (at(0.25, 0.0, 0.0), hard(), true),
        ]
    );
}
