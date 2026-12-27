use api::Update;
use quantities::spatial::{WorldCoordinate, WorldDistance, WorldPosition};
use view::{Belief, BeliefId, BeliefLocation};

use super::Shown;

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

fn instruct(shown: &mut Shown, ids: &[u64]) -> Vec<Update> {
    shown.instruct(ids.iter().copied().map(belief))
}

fn removed(id: u64) -> Update {
    Update::Remove(BeliefId::new(id))
}

#[test]
fn beliefs_never_shown_are_added() {
    let mut shown = Shown::default();

    assert_eq!(
        instruct(&mut shown, &[1, 2]),
        [Update::Add(belief(1)), Update::Add(belief(2))]
    );
}

#[test]
fn beliefs_shown_before_are_changed() {
    let mut shown = Shown::default();
    instruct(&mut shown, &[1, 2]);

    assert_eq!(
        instruct(&mut shown, &[1, 2]),
        [Update::Change(belief(1)), Update::Change(belief(2))]
    );
}

#[test]
fn beliefs_no_longer_held_are_removed_in_id_order() {
    let mut shown = Shown::default();
    instruct(&mut shown, &[1, 2, 4]);

    assert_eq!(
        instruct(&mut shown, &[2, 3]),
        [
            removed(1),
            Update::Change(belief(2)),
            Update::Add(belief(3)),
            removed(4),
        ],
        "1 goes before 2, 4 after the last belief held"
    );
}

#[test]
fn nothing_held_removes_everything_shown() {
    let mut shown = Shown::default();
    instruct(&mut shown, &[2, 3]);

    assert_eq!(instruct(&mut shown, &[]), [removed(2), removed(3)]);
    assert_eq!(instruct(&mut shown, &[]), [], "nothing is removed twice");
}

#[test]
fn a_belief_removed_and_seen_again_is_added_again() {
    let mut shown = Shown::default();
    instruct(&mut shown, &[1]);
    instruct(&mut shown, &[]);

    assert_eq!(instruct(&mut shown, &[1]), [Update::Add(belief(1))]);
}
