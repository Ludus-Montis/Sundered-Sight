use form::{Placement, Pose};
use quantities::{
    progress::Progress,
    spatial::{Rotation, WorldDisplacement},
};
use view::BeliefId;

use super::Posed;
use api::Update;

/// A pose of no joints, its root `height` up.
fn standing(height: f64) -> Pose {
    let at = WorldDisplacement::from_metres(0.0, 0.0, height).expect("a height");
    Pose::new(
        Placement {
            at,
            turn: Rotation::IDENTITY,
        },
        Vec::new(),
    )
}

/// The root's height in what is sent `share` of the way between the ticks, if anything is.
fn sent(posed: &mut Posed, share: f64) -> Option<f64> {
    match posed.update(Progress::new(share).expect("a share of a tick"))? {
        Update::Pose { pose, .. } => Some(pose.root().at.z_metres()),
        _ => None,
    }
}

#[test]
fn the_same_belief_blends_from_its_last_pose() {
    let mut posed = Posed::default();
    let (low, high) = (standing(0.8), standing(1.0));
    posed.record(Some((BeliefId::new(1), &low)));
    posed.record(Some((BeliefId::new(1), &high)));
    assert_eq!(sent(&mut posed, 0.0), Some(0.8));
    let half = sent(&mut posed, 0.5).expect("half way is a change");
    assert!((half - 0.9).abs() < 1e-9, "half way between, got {half}");
}

#[test]
fn another_belief_starts_still_where_it_is() {
    let mut posed = Posed::default();
    let (low, high) = (standing(0.8), standing(1.0));
    posed.record(Some((BeliefId::new(1), &low)));
    posed.record(Some((BeliefId::new(2), &high)));
    assert_eq!(sent(&mut posed, 0.0), Some(1.0));
}

#[test]
fn no_pose_sends_nothing() {
    let mut posed = Posed::default();
    posed.record(Some((BeliefId::new(1), &standing(1.0))));
    posed.record(None);
    assert_eq!(sent(&mut posed, 0.5), None);
}

#[test]
fn a_body_changed_between_ticks_shows_its_latest_pose() {
    let mut posed = Posed::default();
    let one_joint = Pose::new(standing(0.8).root(), vec![Rotation::IDENTITY]);
    posed.record(Some((BeliefId::new(1), &one_joint)));
    posed.record(Some((BeliefId::new(1), &standing(1.0))));
    assert_eq!(sent(&mut posed, 0.5), Some(1.0));
}
