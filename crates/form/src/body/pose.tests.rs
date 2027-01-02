use quantities::spatial::{Rotation, WorldDisplacement};

use super::{PartId, Placement, Pose, PoseError};

fn root(up: f64) -> Placement {
    Placement {
        at: WorldDisplacement::from_metres(0.0, 0.0, up).unwrap_or(WorldDisplacement::ZERO),
        turn: Rotation::IDENTITY,
    }
}

#[test]
fn a_pose_is_rewritten_in_place() {
    let mut pose = Pose::new(root(1.0), vec![Rotation::IDENTITY; 2]);
    let turned = Rotation::IDENTITY.inverse();
    assert_eq!(pose.set(root(0.5), &[turned, turned]), Ok(()));
    assert_eq!(pose, Pose::new(root(0.5), vec![turned, turned]));
    assert_eq!(pose.turn(PartId::new(2)), Some(turned));
}

#[test]
fn a_pose_is_not_rewritten_for_another_body() {
    let mut pose = Pose::new(root(1.0), vec![Rotation::IDENTITY; 2]);
    assert_eq!(
        pose.set(root(0.5), &[Rotation::IDENTITY]),
        Err(PoseError::Mismatch)
    );
    assert_eq!(pose, Pose::new(root(1.0), vec![Rotation::IDENTITY; 2]));
}
