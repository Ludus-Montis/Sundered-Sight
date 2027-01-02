//! What a step is planned by (Decision 0184-7; spec 0184, 4.2 point 9): the capsule, its
//! velocity relative to the hips, and the ground; where a foot lands, and how long a step lasts.
//! In unit types (Decision 0184-16), plain numbers only inside the arithmetic.

use quantities::{
    motion::{Speed, Velocity},
    spatial::{Angle, WorldCoordinate, WorldDistance, WorldPosition},
    time::TimeSpan,
};

use crate::{
    Ground,
    rig::Leg,
    tuning::{BACK_STEP, CADENCE, GRAVITY, SHORTEST_STEP, SIDE_STEP, STRIDE},
};

/// How little a velocity's square can be and still move: below it a planted foot bears the body
/// for ever.
const STILL: f64 = 1e-12;

/// What the feet are stepped by this tick.
pub(crate) struct Stepping<'a> {
    pub(crate) legs: &'a [Leg; 2],
    /// The capsule's feet, in the world.
    pub(crate) at: WorldPosition,
    /// Its velocity: only its horizontal part steps the feet.
    pub(crate) velocity: Velocity,
    /// The way the hips face, east of north.
    pub(crate) heading: Angle,
    pub(crate) ground: &'a dyn Ground,
}

impl Stepping<'_> {
    /// Forward and right of the hips, as unit directions east and north.
    pub(crate) fn axes(&self) -> ([f64; 2], [f64; 2]) {
        let radians = self.heading.radians();
        let (sine, cosine) = (libm::sin(radians), libm::cos(radians));
        ([sine, cosine], [cosine, -sine])
    }

    /// The velocity forward of the hips and to their right, in m/s.
    pub(crate) fn relative(&self) -> (f64, f64) {
        let ([fx, fy], [rx, ry]) = self.axes();
        let (vx, vy) = (self.velocity.x(), self.velocity.y());
        (vx * fx + vy * fy, vx * rx + vy * ry)
    }

    pub(crate) fn speed(&self) -> Speed {
        self.velocity.horizontal().speed()
    }

    /// The leg's length: the shorter hip to ankle at rest.
    pub(crate) fn leg(&self) -> WorldDistance {
        let shortest = self.legs.iter().map(Leg::longest).fold(f64::MAX, f64::min);
        WorldDistance::from_metres(shortest).unwrap_or(WorldDistance::ZERO)
    }

    /// How long one swing lasts: quicker as it speeds up, quicker backwards, and short enough
    /// that a stride stays within the leg's reach.
    pub(crate) fn step_time(&self) -> TimeSpan {
        let (leg, speed) = (self.leg().metres(), self.speed().metres_per_second());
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
        seconds(time.max(SHORTEST_STEP))
    }

    /// How long foot `side`, planted at `at`, can bear the body before its hip passes a stride
    /// beyond it: no time once it has, and `None`, for ever, while the body stands still.
    pub(crate) fn bearable(&self, side: usize, leg: &Leg, at: WorldPosition) -> Option<TimeSpan> {
        let hip = self.spot(side, leg, TimeSpan::ZERO, TimeSpan::ZERO);
        let (vx, vy) = (self.velocity.x(), self.velocity.y());
        let (dx, dy) = (
            at.x.metres() - hip.x.metres(),
            at.y.metres() - hip.y.metres(),
        );
        let stride = STRIDE * self.leg().metres();
        let (a, b, c) = (
            vx * vx + vy * vy,
            dx * vx + dy * vy,
            dx * dx + dy * dy - stride * stride,
        );
        if a < STILL {
            return None;
        }
        let root = b * b - a * c;
        Some(if root < 0.0 {
            TimeSpan::ZERO
        } else {
            seconds((b + root.sqrt()) / a)
        })
    }

    /// Where foot `side` (0 left, 1 right) lands if it lands `remaining` from now, in a swing
    /// `time` long: its ankle over the highest ground under it, heel to toe, so its toes never
    /// stand in a riser; with no ground under it, at the capsule's height. Asks the ground
    /// twice.
    pub(crate) fn target(
        &self,
        side: usize,
        leg: &Leg,
        remaining: TimeSpan,
        time: TimeSpan,
    ) -> WorldPosition {
        let spot = self.spot(side, leg, remaining, time);
        let ground = self.under(leg, spot).unwrap_or(self.at.z);
        let ankle = ground.metres() + leg.ankle_height;
        WorldPosition::new(
            spot.x,
            spot.y,
            WorldCoordinate::from_metres(ankle).unwrap_or(ground),
        )
    }

    /// The highest ground under `leg`'s foot, heel to toe, its ankle over `at`, if there is
    /// ground there. Asks the ground twice.
    pub(crate) fn under(&self, leg: &Leg, at: WorldPosition) -> Option<WorldCoordinate> {
        let [toe_east, toe_north] = self.toe(leg);
        let toe = crate::vector::position([
            at.x.metres() + toe_east,
            at.y.metres() + toe_north,
            self.at.z.metres(),
        ]);
        [Some(WorldPosition::new(at.x, at.y, self.at.z)), toe]
            .into_iter()
            .flatten()
            .filter_map(|probe| self.ground.ground_under(probe))
            .reduce(|a, b| if b > a { b } else { a })
    }

    /// Where across the ground foot `side` lands if it lands `remaining` from now, in a swing
    /// `time` long, at the capsule's height: what choosing a step needs, without asking the
    /// ground.
    pub(crate) fn spot(
        &self,
        side: usize,
        leg: &Leg,
        remaining: TimeSpan,
        time: TimeSpan,
    ) -> WorldPosition {
        let ([fx, fy], [rx, ry]) = self.axes();
        let (forward, right) = self.relative();
        let (remaining, time) = (remaining.seconds(), time.seconds());
        let leads = (side == 0 && right < 0.0) || (side == 1 && right > 0.0);
        let out = if leads { right * time } else { 0.0 };
        let (across, ahead) = (leg.stance[0] + out, leg.stance[1] + forward * time / 2.0);
        let (vx, vy) = (self.velocity.x(), self.velocity.y());
        crate::vector::position([
            self.at.x.metres() + vx * remaining + rx * across + fx * ahead,
            self.at.y.metres() + vy * remaining + ry * across + fy * ahead,
            self.at.z.metres(),
        ])
        .unwrap_or(self.at)
    }

    /// Where `leg`'s toes are from its ankle, east and north, turned to the hips' heading.
    fn toe(&self, leg: &Leg) -> [f64; 2] {
        let ([fx, fy], [rx, ry]) = self.axes();
        let [east, north] = leg.toe;
        [rx * east + fx * north, ry * east + fy * north]
    }
}

/// A span of `time` seconds, none if it isn't one.
fn seconds(time: f64) -> TimeSpan {
    TimeSpan::from_seconds(time).unwrap_or(TimeSpan::ZERO)
}
