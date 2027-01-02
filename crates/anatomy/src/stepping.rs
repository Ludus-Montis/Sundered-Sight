//! What a step is planned by (Decision 0184-7; spec 0184, 4.2 point 9): the capsule, its
//! velocity relative to the hips, and the ground; where a foot lands, and how long a step lasts.

use quantities::spatial::{WorldCoordinate, WorldPosition};

use crate::{
    Ground,
    rig::Leg,
    tuning::{BACK_STEP, CADENCE, GRAVITY, SHORTEST_STEP, SIDE_STEP, STRIDE},
    vector::Vector,
};

/// What the feet are stepped by this tick.
pub(crate) struct Stepping<'a> {
    pub(crate) legs: &'a [Leg; 2],
    /// The capsule's feet, in the world.
    pub(crate) at: Vector,
    /// The horizontal velocity, east and north.
    pub(crate) velocity: [f64; 2],
    /// The way the hips face, radians east of north.
    pub(crate) heading: f64,
    pub(crate) ground: &'a dyn Ground,
}

impl Stepping<'_> {
    /// Forward and right of the hips.
    pub(crate) fn axes(&self) -> ([f64; 2], [f64; 2]) {
        let (sine, cosine) = (libm::sin(self.heading), libm::cos(self.heading));
        ([sine, cosine], [cosine, -sine])
    }

    /// The velocity forward of the hips and to their right.
    pub(crate) fn relative(&self) -> (f64, f64) {
        let ([fx, fy], [rx, ry]) = self.axes();
        let [vx, vy] = self.velocity;
        (vx * fx + vy * fy, vx * rx + vy * ry)
    }

    pub(crate) fn speed(&self) -> f64 {
        let [east, north] = self.velocity;
        east.hypot(north)
    }

    /// The leg's length: the shorter hip to ankle at rest.
    pub(crate) fn leg(&self) -> f64 {
        self.legs.iter().map(Leg::longest).fold(f64::MAX, f64::min)
    }

    /// How long one swing lasts, in seconds: quicker as it speeds up, quicker backwards, and
    /// short enough that a stride stays within the leg's reach.
    pub(crate) fn step_time(&self) -> f64 {
        let (leg, speed) = (self.leg(), self.speed());
        let mut time = (leg / GRAVITY).sqrt() * CADENCE / (1.0 + speed / (GRAVITY * leg).sqrt());
        let (forward, right) = self.relative();
        if forward < 0.0 {
            time *= BACK_STEP;
        }
        if right.abs() * time > SIDE_STEP * leg {
            time = SIDE_STEP * leg / right.abs();
        }
        if forward.abs() * time / 2.0 > STRIDE * leg {
            time = 2.0 * STRIDE * leg / forward.abs();
        }
        time.max(SHORTEST_STEP)
    }

    /// How long foot `side`, planted at `at`, can bear the body before its hip passes a stride
    /// beyond it, in seconds: the first step from standing is quicker, a half step.
    pub(crate) fn bearable(&self, side: usize, leg: &Leg, at: Vector) -> f64 {
        let [hx, hy] = self.spot(side, leg, 0.0, 0.0);
        let ([ax, ay, _], [vx, vy]) = (at, self.velocity);
        let (dx, dy, stride) = (ax - hx, ay - hy, STRIDE * self.leg());
        let (a, b, c) = (
            vx * vx + vy * vy,
            dx * vx + dy * vy,
            dx * dx + dy * dy - stride * stride,
        );
        if a < 1e-12 {
            return f64::MAX;
        }
        let root = b * b - a * c;
        if root < 0.0 {
            0.0
        } else {
            (b + root.sqrt()) / a
        }
    }

    /// Where foot `side` (0 left, 1 right) lands if it lands `remaining` seconds from now, on
    /// the highest ground under it, heel to toe, so its toes never stand in a riser; with no
    /// ground under it, at the capsule's height. Asks the ground twice.
    pub(crate) fn target(&self, side: usize, leg: &Leg, remaining: f64, time: f64) -> Vector {
        let [east, north] = self.spot(side, leg, remaining, time);
        let [_, _, z] = self.at;
        let ground = self.under(leg, [east, north]).unwrap_or(z);
        [east, north, ground + leg.ankle_height]
    }

    /// The highest ground under `leg`'s foot, heel to toe, its ankle at `east`, `north`, if
    /// there is ground there. Asks the ground twice.
    pub(crate) fn under(&self, leg: &Leg, [east, north]: [f64; 2]) -> Option<f64> {
        let [_, _, z] = self.at;
        let [toe_east, toe_north] = self.toe(leg);
        [[east, north], [east + toe_east, north + toe_north]]
            .into_iter()
            .filter_map(|[x, y]| ground_at(self.ground, [x, y, z]))
            .reduce(f64::max)
    }

    /// Where `leg`'s toes are from its ankle, east and north, turned to the hips' heading.
    fn toe(&self, leg: &Leg) -> [f64; 2] {
        let ([fx, fy], [rx, ry]) = self.axes();
        let [east, north] = leg.toe;
        [rx * east + fx * north, ry * east + fy * north]
    }

    /// Where across the ground foot `side` lands if it lands `remaining` seconds from now,
    /// east and north: what choosing a step needs, without asking the ground.
    pub(crate) fn spot(&self, side: usize, leg: &Leg, remaining: f64, time: f64) -> [f64; 2] {
        let ([fx, fy], [rx, ry]) = self.axes();
        let (forward, right) = self.relative();
        let leads = (side == 0 && right < 0.0) || (side == 1 && right > 0.0);
        let out = if leads { right * time } else { 0.0 };
        let (across, ahead) = (leg.stance[0] + out, leg.stance[1] + forward * time / 2.0);
        let ([x, y, _], [vx, vy]) = (self.at, self.velocity);
        [
            x + vx * remaining + rx * across + fx * ahead,
            y + vy * remaining + ry * across + fy * ahead,
        ]
    }
}

/// The ground under `east`, `north`, asked from the capsule's height `up`.
fn ground_at(ground: &dyn Ground, [east, north, up]: Vector) -> Option<f64> {
    let probe = WorldPosition::new(
        WorldCoordinate::from_metres(east).ok()?,
        WorldCoordinate::from_metres(north).ok()?,
        WorldCoordinate::from_metres(up).ok()?,
    );
    ground.ground_under(probe).map(WorldCoordinate::metres)
}
