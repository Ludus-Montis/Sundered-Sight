use std::sync::Arc;

use form::{EntryIndex, Palette, PlaceForm, RegionIndex, SampledVolume, VolumeSample};
use quantities::{
    progress::Progress,
    spatial::{SurfaceDistance, WorldCoordinate, WorldDistance, WorldPosition},
};
use view::{Belief, BeliefContent, BeliefId, BeliefLocation};

use super::Interpolator;

/// Belief `id`, exactly at `x` metres east of the origin.
fn belief(id: u64, x: f64) -> Belief {
    let coordinate =
        |metres| WorldCoordinate::from_metres(metres).expect("test value is a coordinate");
    Belief {
        id: BeliefId::new(id),
        content: BeliefContent::Presence {
            location: BeliefLocation::At {
                at: WorldPosition::new(coordinate(x), coordinate(0.0), coordinate(0.0)),
                precision: WorldDistance::ZERO,
            },
            features: Vec::new(),
            own_body: None,
        },
    }
}

/// Belief `id` of region (0, 0, 0), as `volume`.
fn place(id: u64, volume: &Arc<SampledVolume>) -> Belief {
    Belief {
        id: BeliefId::new(id),
        content: BeliefContent::Place(PlaceForm::Region(Arc::clone(volume))),
    }
}

/// Region (0, 0, 0) seen as open air throughout, behind its own `Arc`.
fn open_air() -> Arc<SampledVolume> {
    let air = VolumeSample {
        distance: SurfaceDistance::from_metres(0.25).expect("test value is finite"),
        entry: EntryIndex::NOTHING,
    };
    let region = RegionIndex { x: 0, y: 0, z: 0 };
    let samples = vec![air; 20 * 20 * 20];
    Arc::new(SampledVolume::new(region, samples, Palette::new()).expect("every sample"))
}

fn halfway() -> Progress {
    Progress::new(0.5).expect("test value is a progress")
}

fn between(interpolator: &Interpolator, progress: Progress) -> Vec<Belief> {
    interpolator.between(progress).collect()
}

#[test]
fn a_new_belief_is_still_where_it_is() {
    let mut interpolator = Interpolator::default();

    interpolator.record([belief(1, 2.0)].into_iter());

    assert_eq!(between(&interpolator, Progress::NONE), [belief(1, 2.0)]);
    assert_eq!(between(&interpolator, halfway()), [belief(1, 2.0)]);
}

#[test]
fn a_belief_recorded_again_is_blended_from_where_it_was() {
    let mut interpolator = Interpolator::default();
    interpolator.record([belief(1, 0.0)].into_iter());

    interpolator.record([belief(1, 2.0)].into_iter());

    assert_eq!(between(&interpolator, Progress::NONE), [belief(1, 0.0)]);
    assert_eq!(between(&interpolator, halfway()), [belief(1, 1.0)]);
    assert_eq!(between(&interpolator, Progress::COMPLETE), [belief(1, 2.0)]);
}

#[test]
fn a_presence_keeps_what_was_made_out_of_it() {
    let made_out = |x| {
        let mut held = belief(1, x);
        if let BeliefContent::Presence { features, .. } = &mut held.content {
            features.push(form::Feature::Colour(form::PerceivedColour::from_srgb([
                1, 2, 3,
            ])));
        }
        held
    };
    let mut interpolator = Interpolator::default();
    interpolator.record([made_out(0.0)].into_iter());
    interpolator.record([made_out(2.0)].into_iter());

    assert_eq!(between(&interpolator, halfway()), [made_out(1.0)]);
}

#[test]
fn a_belief_not_recorded_again_is_dropped() {
    let mut interpolator = Interpolator::default();
    interpolator.record([belief(1, 0.0)].into_iter());

    interpolator.record(std::iter::empty());

    assert_eq!(between(&interpolator, halfway()), []);
}

#[test]
fn one_record_can_keep_drop_and_add_beliefs() {
    let mut interpolator = Interpolator::default();
    interpolator.record([belief(1, 0.0), belief(2, 0.0), belief(4, 0.0)].into_iter());

    interpolator.record([belief(2, 2.0), belief(3, 5.0), belief(5, 6.0)].into_iter());

    assert_eq!(
        between(&interpolator, halfway()),
        [belief(2, 1.0), belief(3, 5.0), belief(5, 6.0)],
        "1 and 4 dropped, 2 blended, 3 and 5 new and still"
    );
}

#[test]
fn many_records_reuse_the_buffers() {
    let mut interpolator = Interpolator::default();
    for x in [0.0, 1.0, 2.0, 3.0] {
        interpolator.record([belief(1, x)].into_iter());
    }

    assert_eq!(between(&interpolator, halfway()), [belief(1, 2.5)]);
}

#[test]
fn a_place_passes_through_unblended_as_its_latest_form() {
    let mut interpolator = Interpolator::default();
    let (first, latest) = (open_air(), open_air());
    interpolator.record([place(1, &first)].into_iter());

    interpolator.record([place(1, &latest)].into_iter());

    for progress in [Progress::NONE, halfway(), Progress::COMPLETE] {
        let shown = between(&interpolator, progress);
        let [
            Belief {
                content: BeliefContent::Place(PlaceForm::Region(volume)),
                ..
            },
        ] = shown.as_slice()
        else {
            panic!("expected the place, got {shown:?}");
        };
        assert!(
            Arc::ptr_eq(volume, &latest),
            "its latest form, shared, not copied"
        );
    }
}
