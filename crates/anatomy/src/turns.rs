//! The turns a pose is made of (Decision 0184-11): world turns asked of parts and made relative
//! to their parents, and the trunk and arms as the lean and the look set them. Shared by the
//! poser each tick and by the capsule, which holds the body leaned (spec 0184, 4.2 point 5).

use form::{PartId, Placement, Pose};
use quantities::spatial::Rotation;

use crate::{
    rig::Rig,
    tuning::{ARM_SWING, PELVIS_LEAN},
    vector::{about, displacement, heading, tilt},
};

/// Asks for `part` to be turned `turn` in the world.
pub(crate) fn want(wanted: &mut [Option<Rotation>], part: PartId, turn: Rotation) {
    if let Some(slot) = wanted.get_mut(part.index()) {
        *slot = Some(turn);
    }
}

/// Sets `part`'s turn from its parent.
pub(crate) fn relative(turns: &mut [Rotation], part: PartId, turn: Rotation) {
    if let Some(slot) = part
        .index()
        .checked_sub(1)
        .and_then(|index| turns.get_mut(index))
    {
        *slot = turn;
    }
}

/// The pelvis's turn: facing `hips` radians east of north, leaning its share of `lean`.
pub(crate) fn pelvis(hips: f64, [east, north]: [f64; 2]) -> Rotation {
    heading(hips).then(tilt([east * PELVIS_LEAN, north * PELVIS_LEAN]))
}

/// The spine shares the lean and the look's turn past the neck from the pelvis to the chest;
/// the neck and head keep the head on the look, right and up from `facing`.
pub(crate) fn want_trunk(
    rig: &Rig,
    wanted: &mut [Option<Rotation>],
    (pelvis, facing): (Rotation, f64),
    lean: [f64; 2],
    [right, up]: [f64; 2],
) {
    let spine = (right.abs() - rig.turning).max(0.0).copysign(right);
    let chest = heading(facing + spine).then(tilt(lean));
    let count = rig.spine.len();
    for (index, &part) in rig.spine.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "a spine is a few parts")]
        let share = (index + 1) as f64 / count as f64;
        want(wanted, part, pelvis.towards(chest, share));
    }
    let head = about([1.0, 0.0, 0.0], up).then(heading(facing + right));
    if let Some(neck) = rig.neck {
        want(wanted, neck, chest.towards(head, 0.5));
    }
    if let Some(part) = rig.head {
        want(wanted, part, head);
    }
}

/// The arm on `side` (0 left, 1 right) hanging plumb, swung forward by `swing` radians within
/// its swing, the hips facing `hips`.
pub(crate) fn want_arm(
    rig: &Rig,
    wanted: &mut [Option<Rotation>],
    side: usize,
    swing: f64,
    hips: f64,
) {
    let most = ARM_SWING.to_radians();
    let swing = swing.max(-most).min(most);
    if let Some(Some(arm)) = rig.arms.get(side) {
        want(
            wanted,
            *arm,
            about([1.0, 0.0, 0.0], swing).then(heading(hips)),
        );
    }
}

/// Every part's turn from its parent into `turns`, and in the world into `world`: a wanted
/// world turn made relative, or its own turn carried down from its parent; `within`, each
/// joint the rig limits held to its range. Linear in the parts.
pub(crate) fn resolve(
    rig: &Rig,
    wanted: &[Option<Rotation>],
    (turns, world): (&mut [Rotation], &mut [Rotation]),
    (root, within): (Rotation, bool),
) {
    if let Some(first) = world.first_mut() {
        *first = root;
    }
    for index in 1..world.len() {
        let parent = rig
            .parents
            .get(index)
            .copied()
            .flatten()
            .and_then(|parent| world.get(parent).copied())
            .unwrap_or(root);
        let wanted = wanted.get(index).copied().flatten();
        let (Some(turn), Some(world)) = (turns.get_mut(index - 1), world.get_mut(index)) else {
            continue;
        };
        let mut relative = wanted.map_or(*turn, |wanted| wanted.then(parent.inverse()));
        if within && let Some(Some((axes, range))) = rig.limits.get(index) {
            relative = axes.within(relative, range);
        }
        *turn = relative;
        *world = relative.then(parent);
    }
}

/// Standing facing north, leaning `lean` as the poser leans it, the arms swung by `swing`
/// radians, the legs and feet plumb: a pose the capsule must hold. Allocates the pose.
pub(crate) fn leaned(rig: &Rig, lean: [f64; 2], swing: f64) -> Pose {
    let parts = rig.parents.len();
    let (mut wanted, mut world) = (vec![None; parts], vec![Rotation::IDENTITY; parts]);
    let mut turns = vec![Rotation::IDENTITY; parts.saturating_sub(1)];
    let root = pelvis(0.0, lean);
    want_trunk(rig, &mut wanted, (root, 0.0), lean, [0.0; 2]);
    for side in 0..2 {
        want_arm(rig, &mut wanted, side, swing, 0.0);
    }
    for leg in rig.legs.iter().flatten() {
        want(&mut wanted, leg.thigh, Rotation::IDENTITY);
        want(&mut wanted, leg.foot, Rotation::IDENTITY);
    }
    resolve(rig, &wanted, (&mut turns, &mut world), (root, false));
    let at = Placement {
        at: displacement([0.0, 0.0, rig.standing]),
        turn: root,
    };
    Pose::new(at, turns)
}
