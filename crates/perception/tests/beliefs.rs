//! Spec 0006, 3a.3 R6: perception believes what it sees; 3a.4 R6: perception believes places
//! (`specs/0006-the-split.md`).
//!
//! Written before the implementation. Observations are built by hand, as a sense would
//! make them: sight, of one observer, exact. Positions are exactly representable, so they
//! are compared exactly.
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail the test on invalid fixtures, or on a belief or observation of the wrong kind"
)]

use std::sync::Arc;

use form::{Palette, PlaceForm, RegionIndex, SampledVolume, SeenIndex, VolumeSample};
use observation::{Noticed, Observation, ObserverId, PerceivedPosition, PresenceNumber, SenseKind};
use perception::Perception;
use quantities::{
    spatial::{SurfaceDistance, WorldCoordinate, WorldDistance, WorldPosition},
    time::{SimDuration, SimTime},
};
use view::{Belief, BeliefContent, BeliefId, BeliefLocation};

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
        noticed: Noticed::Presence {
            number: PresenceNumber::new(number),
            position: PerceivedPosition::At {
                at: at(x, y),
                precision: WorldDistance::ZERO,
            },
            features: Vec::new(),
        },
    }
}

/// Region (`x`, 0, 0) all `distance` from a surface, with nothing made out: perception keeps
/// a volume as it was seen, whatever its palette.
fn volume(x: i64, distance: f64) -> Arc<SampledVolume> {
    let distance = SurfaceDistance::from_metres(distance).expect("test distance is finite");
    let sample = VolumeSample {
        distance,
        seen: SeenIndex::NOTHING,
    };
    let region = RegionIndex { x, y: 0, z: 0 };
    let samples = vec![sample; 20 * 20 * 20];
    Arc::new(SampledVolume::new(region, samples, Palette::new()).expect("every sample"))
}

/// Sight's report, on `tick`, of `volume`.
fn seen_place(volume: &Arc<SampledVolume>, tick: u64) -> Observation {
    Observation {
        observer: ObserverId::new(0),
        sense: SenseKind::Sight,
        when: SimTime::START + SimDuration::from_ticks(tick),
        noticed: Noticed::Place(PlaceForm::Region(Arc::clone(volume))),
    }
}

/// The volume a belief holds of a region.
fn believed_volume(belief: &Belief) -> Arc<SampledVolume> {
    let BeliefContent::Place(PlaceForm::Region(volume)) = &belief.content else {
        panic!("expected a belief of a region, got {belief:?}");
    };
    Arc::clone(volume)
}

/// Where a belief places its thing, and how precisely.
fn placed(belief: &Belief) -> (WorldPosition, WorldDistance) {
    let BeliefContent::Presence { location } = belief.content else {
        panic!("expected a belief of a presence, got {belief:?}");
    };
    let BeliefLocation::At { at, precision } = location;
    (at, precision)
}

fn beliefs(perception: &Perception) -> Vec<Belief> {
    perception.beliefs().collect()
}

#[test]
fn a_new_presence_forms_a_belief_where_it_was_seen() {
    let mut perception = Perception::new();

    perception.believe(&seen(0, 1.5, -2.0, 1));

    let held = beliefs(&perception);
    assert_eq!(held.len(), 1);
    assert_eq!(placed(&held[0]), (at(1.5, -2.0), WorldDistance::ZERO));
}

#[test]
fn a_later_observation_moves_the_same_belief() {
    let mut perception = Perception::new();
    perception.believe(&seen(0, 1.5, -2.0, 1));
    let first = beliefs(&perception)[0].id;

    perception.believe(&seen(0, 2.0, -2.0, 2));

    let held = beliefs(&perception);
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].id, first);
    assert_eq!(placed(&held[0]).0, at(2.0, -2.0));
}

#[test]
fn an_observation_of_the_same_tick_replaces_the_belief() {
    let mut perception = Perception::new();
    perception.believe(&seen(0, 1.5, -2.0, 1));

    perception.believe(&seen(0, 2.0, -2.0, 1));

    let held = beliefs(&perception);
    assert_eq!(held.len(), 1);
    assert_eq!(
        placed(&held[0]).0,
        at(2.0, -2.0),
        "the later report of a tick wins"
    );
}

#[test]
fn an_older_observation_does_not_replace_a_newer_one() {
    let mut perception = Perception::new();
    perception.believe(&seen(0, 2.0, -2.0, 5));

    perception.believe(&seen(0, 1.5, -2.0, 4));

    assert_eq!(placed(&beliefs(&perception)[0]).0, at(2.0, -2.0));
}

#[test]
fn each_presence_is_its_own_belief_in_the_order_formed() {
    let mut perception = Perception::new();
    perception.believe(&seen(5, 1.0, 1.0, 1));
    perception.believe(&seen(2, -3.0, 0.5, 1));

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

// Spec 0006, 3a.4 R6: perception believes places.

#[test]
fn a_new_region_forms_a_belief_of_that_place() {
    let mut perception = Perception::new();
    let seen = volume(0, 1.0);

    perception.believe(&seen_place(&seen, 1));

    let held = beliefs(&perception);
    assert_eq!(held.len(), 1);
    assert!(
        Arc::ptr_eq(&believed_volume(&held[0]), &seen),
        "shared, not copied"
    );
}

#[test]
fn a_later_observation_of_a_region_replaces_its_volume() {
    let mut perception = Perception::new();
    perception.believe(&seen_place(&volume(0, 1.0), 1));
    let first = beliefs(&perception)[0].id;
    let changed = volume(0, -1.0);

    perception.believe(&seen_place(&changed, 2));

    let held = beliefs(&perception);
    assert_eq!(held.len(), 1, "the same place, so the same belief");
    assert_eq!(held[0].id, first);
    assert!(Arc::ptr_eq(&believed_volume(&held[0]), &changed));
}

#[test]
fn an_older_region_observation_does_not_replace_a_newer_one() {
    let mut perception = Perception::new();
    let newer = volume(0, -1.0);
    perception.believe(&seen_place(&newer, 5));

    perception.believe(&seen_place(&volume(0, 1.0), 4));

    assert!(Arc::ptr_eq(
        &believed_volume(&beliefs(&perception)[0]),
        &newer
    ));
}

#[test]
fn presences_and_places_share_one_id_sequence() {
    let mut perception = Perception::new();
    perception.believe(&seen(0, 1.0, 1.0, 1));
    perception.believe(&seen_place(&volume(0, 1.0), 1));
    perception.believe(&seen_place(&volume(1, 1.0), 1));
    perception.believe(&seen(1, 2.0, 1.0, 1));

    let held = beliefs(&perception);
    let kinds: Vec<&str> = held
        .iter()
        .map(|belief| match belief.content {
            BeliefContent::Presence { .. } => "presence",
            BeliefContent::Place(_) => "place",
            BeliefContent::Patch { .. } => "patch",
            BeliefContent::Look { .. } => "look",
            BeliefContent::Stretch { .. } => "stretch",
        })
        .collect();
    assert_eq!(
        kinds,
        ["presence", "place", "place", "presence"],
        "in the order formed"
    );
    let ids: Vec<BeliefId> = held.iter().map(|belief| belief.id).collect();
    assert!(
        ids.windows(2).all(|pair| pair[0] < pair[1]),
        "one rising sequence"
    );
    assert_eq!(
        believed_volume(&held[2]).region(),
        RegionIndex { x: 1, y: 0, z: 0 }
    );
}
