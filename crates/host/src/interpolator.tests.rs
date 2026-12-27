use quantities::{
    progress::Progress,
    spatial::{WorldCoordinate, WorldDistance, WorldPosition},
};
use view::{Belief, BeliefId, BeliefLocation};

use super::Interpolator;

/// Belief `id`, exactly at `x` metres east of the origin.
fn belief(id: u64, x: f64) -> Belief {
    let coordinate =
        |metres| WorldCoordinate::from_metres(metres).expect("test value is a coordinate");
    Belief {
        id: BeliefId::new(id),
        location: BeliefLocation::At {
            at: WorldPosition::new(coordinate(x), coordinate(0.0), coordinate(0.0)),
            precision: WorldDistance::ZERO,
        },
    }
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
