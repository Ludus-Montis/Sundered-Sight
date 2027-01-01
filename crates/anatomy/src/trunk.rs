//! The trunk's lean and the head's look (spec 0184, 4.2 points 8, 10 and 11), each carried
//! from tick to tick: the lean smoothed over a few ticks, the look turned at the head's rate.

use std::f64::consts::TAU;

use crate::{
    Moving,
    rig::Rig,
    tuning::{
        CROUCH_LEAN, GRAVITY, HEAD_TURN_RATE, LEAN_MOST, LEAN_SHARE, LEAN_TIME, MOVING,
        RUNNING_LEAN,
    },
    vector::bearing,
};

/// The lean and the look, from tick to tick.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Trunk {
    /// How far the body leans, east and north, in radians.
    lean: [f64; 2],
    /// How far the head is turned from the facing, right and up, in radians.
    look: [f64; 2],
}

/// `angle` in radians, brought within a half turn either way.
fn wrapped(angle: f64) -> f64 {
    libm::atan2(libm::sin(angle), libm::cos(angle))
}

/// `value` moved towards `goal` by at most `most`, as a pair.
fn approach(value: [f64; 2], goal: [f64; 2], most: f64) -> [f64; 2] {
    let ([x, y], [gx, gy]) = (value, goal);
    let (dx, dy) = (gx - x, gy - y);
    let gap = dx.hypot(dy);
    if gap <= most {
        goal
    } else {
        [x + dx * most / gap, y + dy * most / gap]
    }
}

impl Trunk {
    pub(crate) fn new() -> Trunk {
        Trunk {
            lean: [0.0; 2],
            look: [0.0; 2],
        }
    }

    /// This tick's lean: the share of the angle balance asks for the legs' acceleration,
    /// with a running body's steady lean and a crouch's, smoothed over `LEAN_TIME`.
    pub(crate) fn lean(&mut self, moving: &Moving, crouch: f64, seconds: f64) -> [f64; 2] {
        let (east, north) = (moving.acceleration.x(), moving.acceleration.y());
        let pushed = east.hypot(north);
        let [mut x, mut y] = if pushed > 1e-9 {
            let angle = LEAN_SHARE * libm::atan(pushed / GRAVITY);
            [east / pushed * angle, north / pushed * angle]
        } else {
            [0.0; 2]
        };
        let (fx, fy) = (moving.facing.x(), moving.facing.y());
        let speed = moving.velocity.x().hypot(moving.velocity.y());
        let forward = if moving.running && speed > MOVING {
            RUNNING_LEAN.to_radians()
        } else {
            0.0
        } + CROUCH_LEAN.to_radians() * crouch;
        (x, y) = (x + fx * forward, y + fy * forward);
        let most = LEAN_MOST.to_radians();
        let size = x.hypot(y);
        if size > most {
            (x, y) = (x * most / size, y * most / size);
        }
        let share = 1.0 - libm::exp(-seconds / LEAN_TIME);
        let [lx, ly] = self.lean;
        let gap = (x - lx).hypot(y - ly);
        self.lean = approach(self.lean, [x, y], (gap * share).max(1e-9));
        self.lean
    }

    /// This tick's look, right and up from the facing in radians: towards where it is told
    /// to look, as far as the neck and the spine's share turn, no faster than the head's rate.
    pub(crate) fn look(&mut self, rig: &Rig, moving: &Moving, seconds: f64) -> [f64; 2] {
        let facing = bearing(moving.facing.x(), moving.facing.y());
        let goal = moving.look.map_or([0.0; 2], |look| {
            let turn = rig.turning + rig.spine_turning;
            let right = wrapped(bearing(look.x(), look.y()) - facing);
            let up = libm::asin(look.z().clamp(-1.0, 1.0));
            [
                right.max(-turn).min(turn),
                up.max(rig.nodding.0).min(rig.nodding.1),
            ]
        });
        let most = HEAD_TURN_RATE.turns_per_second() * TAU * seconds;
        self.look = approach(self.look, goal, most);
        self.look
    }
}
