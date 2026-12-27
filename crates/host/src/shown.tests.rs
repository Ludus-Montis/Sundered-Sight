use std::collections::BTreeSet;

use api::Update;
use quantities::spatial::{WorldCoordinate, WorldDistance, WorldPosition};
use view::{Belief, BeliefId, BeliefLocation};

use super::update_for;

fn belief(id: u64) -> Belief {
    let origin = WorldCoordinate::from_metres(0.0).expect("test value is a coordinate");
    Belief {
        id: BeliefId::new(id),
        location: BeliefLocation::At {
            at: WorldPosition::new(origin, origin, origin),
            precision: WorldDistance::ZERO,
        },
    }
}

fn ids(ids: &[u64]) -> BTreeSet<BeliefId> {
    ids.iter().copied().map(BeliefId::new).collect()
}

#[test]
fn a_belief_already_sent_is_a_change_and_is_crossed_off() {
    let mut previous = ids(&[1, 2]);

    assert_eq!(
        update_for(belief(1), &mut previous),
        Update::Change(belief(1))
    );
    assert_eq!(previous, ids(&[2]));
}

#[test]
fn a_belief_not_yet_sent_is_an_add_and_leaves_the_rest_alone() {
    let mut previous = ids(&[2]);

    assert_eq!(update_for(belief(1), &mut previous), Update::Add(belief(1)));
    assert_eq!(previous, ids(&[2]));
}
