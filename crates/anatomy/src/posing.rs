//! Small changes to a pose that the body's rules share.

use form::{PartId, Pose};
use quantities::spatial::{Angle, Direction, Rotation};

/// `pose` with `joint` bent by `flex` about `bends` (in its parent's frame), in place of its
/// turn; `pose` unchanged for the root or a part it hasn't.
pub(crate) fn flexed(pose: &Pose, joint: PartId, bends: [f64; 3], flex: Angle) -> Pose {
    let [x, y, z] = bends;
    let Ok(axis) = Direction::from_components(x, y, z) else {
        return pose.clone();
    };
    let Some(slot) = joint.index().checked_sub(1) else {
        return pose.clone();
    };
    let mut turns: Vec<Rotation> = (1..)
        .map_while(|index| pose.turn(PartId::new(index)))
        .collect();
    if let Some(turn) = turns.get_mut(slot) {
        *turn = Rotation::about(axis, flex);
    }
    Pose::new(pose.root(), turns)
}
