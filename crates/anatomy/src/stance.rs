//! The legs and arms each tick (spec 0184, 4.2 points 9 to 11): on the ground, the pelvis set
//! at a height every foot can reach, each leg solved to its foot, the arms swinging against
//! the legs; in the air, the tuck by its share.

use quantities::{
    spatial::{Angle, Rotation},
    time::TimeSpan,
};

use crate::{
    Ground, Moving,
    gait::{Gait, Placed},
    legs::{heights, reach},
    rig::{Leg, Rig},
    stepping::Stepping,
    tuning::{ARM_GAIT, ARM_SWING, MOST_REACH, MOVING},
    turns::{relative, want, want_arm},
    vector::{Vector, about, add, dot, heading, less, point, turned},
};

/// How the feet stand this tick, from the gait's step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Footing {
    /// A body without two legs: it stands at rest.
    Legless,
    /// Off the ground, tucked by `rising`'s share.
    Air { rising: f64 },
    /// On the ground: each foot in the world, the capsule's feet, and the share of a leg's
    /// length it reaches at most.
    Ground {
        feet: [Placed; 2],
        at: Vector,
        share: f64,
    },
}

/// This tick's step of the gait, `tick` long, the hips facing `hips`: taken once a tick,
/// however often the legs are then posed.
pub(crate) fn footing(
    rig: &Rig,
    gait: &mut Gait,
    moving: &Moving,
    ground: &impl Ground,
    (hips, tick): (f64, TimeSpan),
) -> Footing {
    let Some(legs) = rig.legs.as_ref() else {
        return Footing::Legless;
    };
    if !moving.on_ground {
        gait.lift_all();
        return Footing::Air {
            rising: moving.rising.unwrap_or(0.0).clamp(0.0, 1.0),
        };
    }
    let stepping = Stepping {
        legs,
        at: moving.at,
        velocity: moving.velocity,
        heading: Angle::from_radians(hips).unwrap_or(Angle::ZERO),
        ground,
    };
    let feet = gait.step(&stepping, tick);
    let at = point(moving.at);
    let moves = stepping.speed().metres_per_second() > MOVING;
    let share = if moves || feet.iter().any(|foot| !foot.planted) {
        MOST_REACH
    } else {
        1.0
    };
    Footing::Ground { feet, at, share }
}

/// What the legs and arms write into: the poser's rig and turns, borrowed for a posing.
pub(crate) struct Limbs<'a> {
    pub(crate) rig: &'a Rig,
    pub(crate) wanted: &'a mut [Option<Rotation>],
    pub(crate) turns: &'a mut [Rotation],
}

/// The way the hips face, as a horizontal vector.
fn forward(hips: f64) -> Vector {
    [libm::sin(hips), libm::cos(hips), 0.0]
}

impl Limbs<'_> {
    /// Poses the legs and arms on `footing`, the pelvis turned `pelvis` and the hips facing
    /// `hips`, crouched by `crouch`, the pelvis no higher than `ceiling`; returns the pelvis's
    /// height above the capsule's feet.
    pub(crate) fn pose(
        &mut self,
        footing: &Footing,
        (pelvis, hips): (Rotation, f64),
        (crouch, ceiling): (f64, f64),
    ) -> f64 {
        let rig = self.rig;
        let (Some(legs), Footing::Ground { feet, at, share }) = (rig.legs.as_ref(), footing) else {
            if let (Some(legs), Footing::Air { rising }) = (rig.legs.as_ref(), footing) {
                self.tuck(legs, *rising, hips);
            }
            return rig.standing;
        };
        let wanted = rig.standing - crouch * (rig.standing - crouched(legs, pelvis));
        let height = held(legs, feet, *at, pelvis, wanted.min(ceiling), *share);
        self.solve(legs, feet, (*at, pelvis, hips), (height, *share, crouch));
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
            let ankle = less(point(foot.at), at);
            let (thigh, bend) = reach(leg, hip, ankle, (forward(hips), leg.longest() * share));
            want(self.wanted, leg.thigh, thigh);
            relative(self.turns, leg.shin, about(leg.axis, bend));
            want(self.wanted, leg.foot, heading(foot.heading.radians()));
            let [_, _, drop] = less(hip, ankle);
            let ahead = dot(less(ankle, hip), forward(hips));
            let swing = -ARM_GAIT * libm::atan2(ahead, drop) - crouch * ARM_SWING.to_radians();
            want_arm(self.rig, self.wanted, side, swing, hips);
        }
    }

    /// In the air: the thighs raised by half the knees' most and the knees bent to it, by
    /// the rise's `share` (the pose `Body::tuck` measures); the arms hanging.
    fn tuck(&mut self, legs: &[Leg; 2], share: f64, hips: f64) {
        for (side, leg) in legs.iter().enumerate() {
            let knee = leg.bend.1;
            let thigh = (knee / 2.0).min(leg.hip_bend.1) * share;
            relative(self.turns, leg.thigh, about(leg.hip_axis, thigh));
            relative(self.turns, leg.shin, about(leg.axis, knee * share));
            want_arm(self.rig, self.wanted, side, 0.0, hips);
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
        let ankle = less(point(foot.at), at);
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
