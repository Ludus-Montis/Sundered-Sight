//! The legs and arms each tick (spec 0184, 4.2 points 9 to 11): on the ground, the pelvis set
//! at a height every foot can reach, each leg solved to its foot, the arms swinging against
//! the legs; in the air, the tuck by its share.

use quantities::spatial::Rotation;

use crate::{
    Ground, Moving,
    gait::{Gait, Placed, Stepping},
    legs::{heights, reach},
    poser::{relative, want},
    rig::{Leg, Rig},
    tuning::{ARM_GAIT, ARM_SWING, MOST_REACH, MOVING, PELVIS_RISE},
    vector::{Vector, about, add, dot, heading, less, turned},
};

/// What the legs write into: the poser's rig, gait and turns, borrowed for a tick.
pub(crate) struct Stance<'a> {
    pub(crate) rig: &'a Rig,
    pub(crate) gait: &'a mut Gait,
    pub(crate) wanted: &'a mut [Option<Rotation>],
    pub(crate) turns: &'a mut [Rotation],
}

/// The way the hips face, as a horizontal vector.
fn forward(hips: f64) -> Vector {
    [libm::sin(hips), libm::cos(hips), 0.0]
}

impl Stance<'_> {
    /// Poses the legs and arms this tick; returns the pelvis's height above the capsule's feet.
    pub(crate) fn legs(
        &mut self,
        moving: &Moving,
        ground: &impl Ground,
        (pelvis, hips): (Rotation, f64),
        (crouch, before): (f64, Option<f64>),
        seconds: f64,
    ) -> f64 {
        let rig = self.rig;
        let Some(legs) = rig.legs.as_ref() else {
            return rig.standing;
        };
        if !moving.on_ground {
            self.gait.lift_all();
            self.tuck(legs, moving.rising.unwrap_or(0.0), hips);
            return rig.standing;
        }
        let at = [
            moving.at.x.metres(),
            moving.at.y.metres(),
            moving.at.z.metres(),
        ];
        let stepping = Stepping {
            legs,
            at,
            velocity: [moving.velocity.x(), moving.velocity.y()],
            heading: hips,
            ground,
        };
        let feet = self.gait.step(&stepping, seconds);
        let moved = moving.velocity.x().hypot(moving.velocity.y()) > MOVING;
        let wanted = rig.standing - crouch * (rig.standing - crouched(legs, pelvis));
        let wanted = before.map_or(wanted, |before| wanted.min(before + PELVIS_RISE * seconds));
        let share = if moved || feet.iter().any(|foot| !foot.planted) {
            MOST_REACH
        } else {
            1.0
        };
        let height = held(legs, &feet, at, pelvis, wanted, share);
        self.solve(legs, &feet, (at, pelvis, hips), (height, share, crouch));
        height
    }

    /// Each leg solved to its foot from a pelvis `height` up, and its arm swung against it.
    fn solve(
        &mut self,
        legs: &[Leg; 2],
        feet: &[Placed; 2],
        (at, pelvis, hips): (Vector, Rotation, f64),
        (height, share, crouch): (f64, f64, f64),
    ) {
        for ((side, leg), foot) in legs.iter().enumerate().zip(feet.iter().copied()) {
            let hip = add([0.0, 0.0, height], turned(pelvis, leg.hip));
            let ankle = less(foot.at, at);
            let (thigh, bend) = reach(leg, hip, ankle, (forward(hips), leg.longest() * share));
            want(self.wanted, leg.thigh, thigh);
            relative(self.turns, leg.shin, about(leg.axis, bend));
            want(self.wanted, leg.foot, heading(foot.heading));
            let [_, _, drop] = less(hip, ankle);
            let ahead = dot(less(ankle, hip), forward(hips));
            let swing = -ARM_GAIT * libm::atan2(ahead, drop) - crouch * ARM_SWING.to_radians();
            self.arm(side, swing, hips);
        }
    }

    /// The arm on `side` hanging plumb, swung forward by `swing` radians within its swing.
    fn arm(&mut self, side: usize, swing: f64, hips: f64) {
        let most = ARM_SWING.to_radians();
        let swing = swing.max(-most).min(most);
        if let Some(Some(arm)) = self.rig.arms.get(side) {
            want(
                self.wanted,
                *arm,
                about([1.0, 0.0, 0.0], swing).then(heading(hips)),
            );
        }
    }

    /// In the air: the thighs raised by half the knees' most and the knees bent to it, by
    /// the rise's `share` (the pose `Body::tuck` measures); the arms hanging.
    fn tuck(&mut self, legs: &[Leg; 2], share: f64, hips: f64) {
        let share = share.clamp(0.0, 1.0);
        for (side, leg) in legs.iter().enumerate() {
            let knee = leg.bend.1;
            let thigh = (knee / 2.0).min(leg.hip_bend.1) * share;
            relative(self.turns, leg.thigh, about(leg.hip_axis, thigh));
            relative(self.turns, leg.shin, about(leg.axis, knee * share));
            self.arm(side, 0.0, hips);
        }
    }
}

/// The pelvis's height in the deepest crouch: each hip above its ankle, the knee at its most.
fn crouched(legs: &[Leg; 2], pelvis: Rotation) -> f64 {
    legs.iter()
        .map(|leg| {
            let [_, _, hip] = turned(pelvis, leg.hip);
            leg.ankle_height + leg.shortest() - hip
        })
        .fold(f64::MIN, f64::max)
}

/// The pelvis's height nearest `wanted` at which every foot is within its leg's reach: the
/// planted feet held first, then the swinging one if it can be; a leg reaching no more than
/// `share` of its length (`MOST_REACH` while stepping, so a straight knee never snaps).
fn held(
    legs: &[Leg; 2],
    feet: &[Placed; 2],
    at: Vector,
    pelvis: Rotation,
    wanted: f64,
    share: f64,
) -> f64 {
    let bounds = |leg: &Leg, foot: &Placed| {
        let hip = turned(pelvis, leg.hip);
        let ankle = less(foot.at, at);
        let [x, y, z] = less(ankle, hip);
        let (low, high) = heights(x.hypot(y), leg.shortest(), leg.longest() * share);
        (z + low, z + high)
    };
    let mut height = wanted;
    for planted in [false, true] {
        for (leg, foot) in legs
            .iter()
            .zip(feet)
            .filter(|(_, foot)| foot.planted == planted)
        {
            let (low, high) = bounds(leg, foot);
            height = height.max(low).min(high);
        }
    }
    height
}
