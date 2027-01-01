//! The whole-body refinement's goal (Decision 0184-11 point 3): balance. The point balance
//! needs is the centre of mass carried down along gravity and the legs' acceleration; it
//! should stand over the capsule's axis, where the gait keeps the feet, as the rest pose's
//! own balance stands over its ankles. A small slack lets the legs' swing rock nothing.

use quantities::spatial::Rotation;

use crate::{
    balance::{centre, positions},
    rig::Rig,
    tuning::{BALANCE_GAIN, BALANCE_SLACK, GRAVITY, LEAN_MOST},
    vector::Vector,
};

/// What the balance is measured against this tick: the legs' acceleration, east and north,
/// in m/s².
pub(crate) struct Balancing {
    pub(crate) acceleration: [f64; 2],
}

/// How far, east and north, past the slack the point balance needs lies from where it should,
/// the parts turned in the world as `world` says and the pelvis `height` up. Reuses `at` for
/// the parts' joints; linear in the parts.
pub(crate) fn imbalance(
    rig: &Rig,
    (world, at): (&[Rotation], &mut Vec<Vector>),
    height: f64,
    balancing: &Balancing,
) -> [f64; 2] {
    positions(rig, world, [0.0, 0.0, height], at);
    let [cx, cy, cz] = centre(&rig.points, at.iter().copied().zip(world.iter().copied()));
    let [ax, ay] = balancing.acceleration;
    let [px, py] = rig.poise;
    let (east, north) = (cx - cz * ax / GRAVITY - px, cy - cz * ay / GRAVITY - py);
    let off = east.hypot(north);
    let past = if off > BALANCE_SLACK {
        (off - BALANCE_SLACK) / off
    } else {
        0.0
    };
    [east * past, north * past]
}

/// `lean` moved to answer `imbalance`, no further than the most the body leans.
pub(crate) fn rebalanced([x, y]: [f64; 2], [ex, ey]: [f64; 2]) -> [f64; 2] {
    let (x, y) = (x - BALANCE_GAIN * ex, y - BALANCE_GAIN * ey);
    let (size, most) = (x.hypot(y), LEAN_MOST.to_radians());
    if size > most {
        [x * most / size, y * most / size]
    } else {
        [x, y]
    }
}
