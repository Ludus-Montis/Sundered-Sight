//! Spec 0006, 3a.3 R6: perception believes what it sees (`specs/0006-the-split.md`).
//!
//! Written before the implementation. Observations are built by hand, as a sense would
//! make them: sight, of one observer, exact. Positions are exactly representable, so they
//! are compared exactly.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use observation::{
    Noticed, Observation, ObserverId, PerceivedPosition, PresenceNumber, SenseKind, Subject,
};
use perception::Perception;
use quantities::{
    spatial::{WorldCoordinate, WorldDistance, WorldPosition},
    time::{SimDuration, SimTime},
};
use view::{Belief, BeliefId, BeliefLocation};

fn at(x: f64, y: f64) -> WorldPosition {
    let coordinate =
        |metres| WorldCoordinate::from_metres(metres).expect("test value is a coordinate");
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(0.0))
}

/// Sight's report, on `tick`, of presence `number` at `x`, `y`.
fn seen(number: u64, x: f64, y: f64, tick: u64) -> Observation {
    Observation {
        observer: ObserverId::new(0),
        sense: SenseKind::Sight,
        when: SimTime::START + SimDuration::from_ticks(tick),
        noticed: Noticed {
            subject: Subject::Presence(PresenceNumber::new(number)),
            position: PerceivedPosition::At {
                at: at(x, y),
                precision: WorldDistance::ZERO,
            },
            features: Vec::new(),
        },
    }
}

/// Where a belief places its thing, and how precisely.
fn placed(belief: &Belief) -> (WorldPosition, WorldDistance) {
    let BeliefLocation::At { at, precision } = belief.location;
    (at, precision)
}

fn beliefs(perception: &Perception) -> Vec<Belief> {
    perception.beliefs().collect()
}

#[test]
fn a_new_presence_forms_a_belief_where_it_was_seen() {
    let mut perception = Perception::new();

    perception.observe(&seen(0, 1.5, -2.0, 1));

    let held = beliefs(&perception);
    assert_eq!(held.len(), 1);
    assert_eq!(placed(&held[0]), (at(1.5, -2.0), WorldDistance::ZERO));
}

#[test]
fn a_later_observation_moves_the_same_belief() {
    let mut perception = Perception::new();
    perception.observe(&seen(0, 1.5, -2.0, 1));
    let first = beliefs(&perception)[0].id;

    perception.observe(&seen(0, 2.0, -2.0, 2));

    let held = beliefs(&perception);
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].id, first);
    assert_eq!(placed(&held[0]).0, at(2.0, -2.0));
}

#[test]
fn an_older_observation_does_not_replace_a_newer_one() {
    let mut perception = Perception::new();
    perception.observe(&seen(0, 2.0, -2.0, 5));

    perception.observe(&seen(0, 1.5, -2.0, 4));

    assert_eq!(placed(&beliefs(&perception)[0]).0, at(2.0, -2.0));
}

#[test]
fn each_presence_is_its_own_belief_in_the_order_formed() {
    let mut perception = Perception::new();
    perception.observe(&seen(5, 1.0, 1.0, 1));
    perception.observe(&seen(2, -3.0, 0.5, 1));

    let held = beliefs(&perception);

    assert_eq!(held.len(), 2);
    assert_eq!(
        placed(&held[0]).0,
        at(1.0, 1.0),
        "the belief formed first comes first"
    );
    assert_eq!(placed(&held[1]).0, at(-3.0, 0.5));
    let ids: Vec<BeliefId> = held.iter().map(|belief| belief.id).collect();
    assert!(ids[0] < ids[1]);
}
