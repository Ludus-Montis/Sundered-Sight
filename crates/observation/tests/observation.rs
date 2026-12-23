//! Spec 0006, 3a.2: the observation types, through the crate's public API
//! (`specs/0006-the-split.md`).
//!
//! Written before the implementation. Sight's behaviour is tested in
//! `game-sim/tests/sight.rs`; these tests check that a sense outside this crate can build
//! an observation from public parts, and that every part reads back.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use observation::{
    Feature, Noticed, Observation, ObserverId, PerceivedPosition, PresenceNumber, SenseKind,
    Subject,
};
use quantities::{
    spatial::{WorldCoordinate, WorldDistance, WorldPosition},
    time::{SimDuration, SimTime},
};

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let coordinate =
        |metres| WorldCoordinate::from_metres(metres).expect("test value is a coordinate");
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn sighting() -> Observation {
    Observation {
        observer: ObserverId::new(7),
        sense: SenseKind::Sight,
        when: SimTime::START + SimDuration::from_ticks(12),
        noticed: Noticed {
            subject: Subject::Presence(PresenceNumber::new(3)),
            position: PerceivedPosition::At {
                at: at(1.5, -2.0, 0.25),
                precision: WorldDistance::ZERO,
            },
            features: Vec::new(),
        },
    }
}

#[test]
fn an_observation_reads_back_what_was_reported() {
    let observation = sighting();

    assert_eq!(observation.observer, ObserverId::new(7));
    assert_eq!(observation.sense, SenseKind::Sight);
    assert_eq!(
        observation.when,
        SimTime::START + SimDuration::from_ticks(12)
    );
    assert_eq!(
        observation.noticed.subject,
        Subject::Presence(PresenceNumber::new(3))
    );
    assert_eq!(
        observation.noticed.position,
        PerceivedPosition::At {
            at: at(1.5, -2.0, 0.25),
            precision: WorldDistance::ZERO,
        }
    );
    let no_features: &[Feature] = &[];
    assert_eq!(observation.noticed.features, no_features);
}

#[test]
fn observations_are_equal_by_every_part() {
    let later = Observation {
        when: SimTime::START + SimDuration::from_ticks(13),
        ..sighting()
    };
    let elsewhere = Observation {
        noticed: Noticed {
            position: PerceivedPosition::At {
                at: at(1.5, -2.0, 0.5),
                precision: WorldDistance::ZERO,
            },
            ..sighting().noticed
        },
        ..sighting()
    };

    assert_eq!(sighting(), sighting());
    assert_ne!(sighting(), later);
    assert_ne!(sighting(), elsewhere);
}

#[test]
fn a_presence_number_first_given_later_is_greater() {
    assert!(PresenceNumber::new(4) > PresenceNumber::new(3));
    assert_eq!(PresenceNumber::new(3), PresenceNumber::new(3));
}

#[test]
fn observers_are_told_apart_by_their_ids() {
    assert_eq!(ObserverId::new(7), ObserverId::new(7));
    assert_ne!(ObserverId::new(7), ObserverId::new(8));
}

#[test]
fn sense_kinds_are_ordered_so_they_can_key_a_map() {
    // Spec 0006, 3a.3: perception keys what it follows by sense and presence number.
    let kinds: std::collections::BTreeSet<SenseKind> = [SenseKind::Sight].into_iter().collect();

    assert_eq!(kinds.len(), 1);
}
