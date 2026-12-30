use std::sync::Arc;

use api::Update;
use form::{Palette, PlaceForm, RegionIndex, SampledVolume, SeenIndex, VolumeSample};
use quantities::spatial::{SurfaceDistance, WorldCoordinate, WorldDistance, WorldPosition};
use view::{Belief, BeliefContent, BeliefId, BeliefLocation};

use super::Shown;

/// Belief `id` of a presence `x` metres east of the origin.
fn moved(id: u64, x: f64) -> Belief {
    let coordinate = |m| WorldCoordinate::from_metres(m).expect("test value is a coordinate");
    let origin = coordinate(0.0);
    Belief {
        id: BeliefId::new(id),
        content: BeliefContent::Presence {
            location: BeliefLocation::At {
                at: WorldPosition::new(coordinate(x), origin, origin),
                precision: WorldDistance::ZERO,
            },
        },
    }
}

/// Belief `id` of a presence at the origin.
fn belief(id: u64) -> Belief {
    moved(id, 0.0)
}

/// Region (0, 0, 0) seen as open air throughout, behind its own `Arc`.
fn open_air() -> Arc<SampledVolume> {
    let air = VolumeSample {
        distance: SurfaceDistance::from_metres(0.25).expect("test value is finite"),
        seen: SeenIndex::NOTHING,
    };
    let region = RegionIndex { x: 0, y: 0, z: 0 };
    let samples = vec![air; 20 * 20 * 20];
    Arc::new(SampledVolume::new(region, samples, Palette::new()).expect("every sample"))
}

fn place(id: u64, volume: &Arc<SampledVolume>) -> Belief {
    Belief {
        id: BeliefId::new(id),
        content: BeliefContent::Place(PlaceForm::Region(Arc::clone(volume))),
    }
}

fn instruct(shown: &mut Shown, beliefs: &[Belief]) -> Vec<Update> {
    shown.instruct(beliefs.iter().cloned())
}

fn removed(id: u64) -> Update {
    Update::Remove(BeliefId::new(id))
}

#[test]
fn beliefs_never_shown_are_added() {
    let mut shown = Shown::default();

    assert_eq!(
        instruct(&mut shown, &[belief(1), belief(2)]),
        [Update::Add(belief(1)), Update::Add(belief(2))]
    );
}

#[test]
fn beliefs_shown_before_are_changed_only_when_they_differ() {
    let mut shown = Shown::default();
    instruct(&mut shown, &[belief(1), belief(2)]);

    assert_eq!(
        instruct(&mut shown, &[belief(1), moved(2, 1.5)]),
        [Update::Change(moved(2, 1.5))],
        "1 is shown as it is, so nothing is sent for it"
    );
    assert_eq!(instruct(&mut shown, &[belief(1), moved(2, 1.5)]), []);
}

#[test]
fn beliefs_no_longer_held_are_removed_in_id_order() {
    let mut shown = Shown::default();
    instruct(&mut shown, &[belief(1), belief(2), belief(4)]);

    assert_eq!(
        instruct(&mut shown, &[belief(2), belief(3)]),
        [removed(1), Update::Add(belief(3)), removed(4)],
        "1 goes before 3, 4 after the last belief held; 2 is unchanged"
    );
}

#[test]
fn nothing_held_removes_everything_shown() {
    let mut shown = Shown::default();
    instruct(&mut shown, &[belief(2), belief(3)]);

    assert_eq!(instruct(&mut shown, &[]), [removed(2), removed(3)]);
    assert_eq!(instruct(&mut shown, &[]), [], "nothing is removed twice");
}

#[test]
fn a_belief_removed_and_seen_again_is_added_again() {
    let mut shown = Shown::default();
    instruct(&mut shown, &[belief(1)]);
    instruct(&mut shown, &[]);

    assert_eq!(instruct(&mut shown, &[belief(1)]), [Update::Add(belief(1))]);
}

#[test]
fn a_place_is_unchanged_while_its_volume_is_the_same_arc() {
    let mut shown = Shown::default();
    let volume = open_air();
    instruct(&mut shown, &[place(1, &volume)]);

    assert_eq!(instruct(&mut shown, &[place(1, &volume)]), []);
}

#[test]
fn a_place_with_a_new_volume_is_changed_even_if_its_samples_match() {
    let mut shown = Shown::default();
    instruct(&mut shown, &[place(1, &open_air())]);
    let resampled = open_air();

    assert_eq!(
        instruct(&mut shown, &[place(1, &resampled)]),
        [Update::Change(place(1, &resampled))],
        "compared by identity, never sample by sample"
    );
}

/// Belief `id` of a stretch over `samples`, read as `stone`'s name says.
fn stretch(id: u64, samples: &Arc<[WorldPosition]>, name: &str) -> Belief {
    let kind = view::KnownKind {
        id: view::KindId::new(0),
        name: Some(name.to_owned()),
        apart: Vec::new(),
    };
    Belief {
        id: BeliefId::new(id),
        content: BeliefContent::Stretch {
            samples: Arc::clone(samples),
            reading: view::Reading {
                broader: None,
                guess: None,
                others: vec![kind],
                features: Vec::new(),
                substance: Vec::new(),
            },
        },
    }
}

fn samples() -> Arc<[WorldPosition]> {
    let coordinate = |m| WorldCoordinate::from_metres(m).expect("test value is a coordinate");
    Arc::from([WorldPosition::new(
        coordinate(1.0),
        coordinate(2.0),
        coordinate(0.5),
    )])
}

#[test]
fn a_stretch_is_changed_when_its_samples_or_its_reading_change() {
    let mut shown = Shown::default();
    let held = samples();
    instruct(&mut shown, &[stretch(1, &held, "stone")]);

    assert_eq!(
        instruct(&mut shown, &[stretch(1, &held, "stone")]),
        [],
        "the same samples, by identity, and the same reading"
    );
    let resampled = samples();
    assert_eq!(
        instruct(&mut shown, &[stretch(1, &resampled, "stone")]),
        [Update::Change(stretch(1, &resampled, "stone"))],
        "new samples, even if they match"
    );
    assert_eq!(
        instruct(&mut shown, &[stretch(1, &resampled, "slate")]),
        [Update::Change(stretch(1, &resampled, "slate"))],
        "the same samples, read anew"
    );
}
