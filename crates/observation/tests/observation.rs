//! Spec 0006, 3a.2: the observation types, through the crate's public API
//! (`specs/0006-the-split.md`); and 3a.4: what is noticed comes in kinds, presences and places
//! (Decision 0108-2).
//!
//! Written before the implementation. Sight's behaviour is tested in
//! `senses/tests/sight.rs` and `sight_of_terrain.rs`; these tests check that a sense outside
//! this crate can build an observation from public parts, and that every part reads back.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use std::sync::Arc;

use form::{EntryIndex, Palette, PlaceForm, RegionIndex, SampledVolume, VolumeSample};
use observation::{
    Feature, Noticed, Observation, ObserverId, PerceivedPosition, PresenceNumber, SenseKind,
};
use quantities::{
    spatial::{SurfaceDistance, WorldCoordinate, WorldDistance, WorldPosition},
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
        noticed: Noticed::Presence {
            number: PresenceNumber::new(3),
            position: PerceivedPosition::At {
                at: at(1.5, -2.0, 0.25),
                precision: WorldDistance::ZERO,
            },
            features: Vec::new(),
        },
    }
}

/// Region (0, 0, 0) seen as open air throughout: 20³ samples, its own and its apron.
fn open_air() -> Arc<SampledVolume> {
    let air = VolumeSample {
        distance: SurfaceDistance::from_metres(0.25).expect("test distance is finite"),
        entry: EntryIndex::NOTHING,
    };
    let region = RegionIndex { x: 0, y: 0, z: 0 };
    let samples = vec![air; 20 * 20 * 20];
    Arc::new(SampledVolume::new(region, samples, Palette::new()).expect("every sample is there"))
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
    let Noticed::Presence {
        number,
        position,
        features,
    } = observation.noticed
    else {
        panic!("a sighting is of a presence");
    };
    assert_eq!(number, PresenceNumber::new(3));
    assert_eq!(
        position,
        PerceivedPosition::At {
            at: at(1.5, -2.0, 0.25),
            precision: WorldDistance::ZERO,
        }
    );
    let no_features: &[Feature] = &[];
    assert_eq!(features, no_features);
}

#[test]
fn a_place_is_noticed_by_its_form() {
    let volume = open_air();
    let observation = Observation {
        noticed: Noticed::Place(PlaceForm::Region(Arc::clone(&volume))),
        ..sighting()
    };

    let Noticed::Place(PlaceForm::Region(seen)) = &observation.noticed else {
        panic!("a region is a place");
    };
    assert!(
        Arc::ptr_eq(seen, &volume),
        "the volume is shared, not copied"
    );
    assert_eq!(seen.region(), RegionIndex { x: 0, y: 0, z: 0 });
    assert_eq!(
        seen.sample_at(at(1.0, 1.0, 1.0)).map(|s| s.entry),
        Some(EntryIndex::NOTHING)
    );
}

#[test]
fn observations_are_equal_by_every_part() {
    let later = Observation {
        when: SimTime::START + SimDuration::from_ticks(13),
        ..sighting()
    };
    let elsewhere = Observation {
        noticed: Noticed::Presence {
            number: PresenceNumber::new(3),
            position: PerceivedPosition::At {
                at: at(1.5, -2.0, 0.5),
                precision: WorldDistance::ZERO,
            },
            features: Vec::new(),
        },
        ..sighting()
    };
    let a_place = Observation {
        noticed: Noticed::Place(PlaceForm::Region(open_air())),
        ..sighting()
    };

    assert_eq!(sighting(), sighting());
    assert_ne!(sighting(), later);
    assert_ne!(sighting(), elsewhere);
    assert_ne!(sighting(), a_place);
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
