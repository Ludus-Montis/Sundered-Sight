//! The gait (Decision 0184-7; spec 0184, 4.2 point 9): each foot's next placement planned from
//! the velocity relative to the hips, one foot swinging at a time, so a planted foot never
//! slides. Forward, a foot lands half a stride ahead; sideways the leading foot steps out and
//! the other closes to its hip, never crossing; backwards the steps are quicker and shorter.

use quantities::spatial::{WorldCoordinate, WorldPosition};

use crate::{
    Ground,
    rig::Leg,
    tuning::{
        BACK_STEP, CADENCE, GRAVITY, MOVING, SETTLED, SHORTEST_STEP, SIDE_STEP, STEP_LIFT, STRIDE,
    },
    vector::Vector,
};

/// One foot, from tick to tick.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Foot {
    /// Off the ground.
    Free,
    /// Planted, its ankle at `at` in the world, facing `heading` radians east of north.
    Planted { at: Vector, heading: f64 },
    /// Swinging from `from`, `progress` of the way to its next spot, in `time` seconds at
    /// most.
    Swinging {
        from: Vector,
        progress: f64,
        time: f64,
    },
}

/// Where a foot's ankle is this tick, in the world, and the way it faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Placed {
    pub(crate) at: Vector,
    pub(crate) heading: f64,
    pub(crate) planted: bool,
}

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
    fn axes(&self) -> ([f64; 2], [f64; 2]) {
        let (sine, cosine) = (libm::sin(self.heading), libm::cos(self.heading));
        ([sine, cosine], [cosine, -sine])
    }

    /// The velocity forward of the hips and to their right.
    fn relative(&self) -> (f64, f64) {
        let ([fx, fy], [rx, ry]) = self.axes();
        let [vx, vy] = self.velocity;
        (vx * fx + vy * fy, vx * rx + vy * ry)
    }

    fn speed(&self) -> f64 {
        let [east, north] = self.velocity;
        east.hypot(north)
    }

    /// The leg's length: the shorter hip to ankle at rest.
    fn leg(&self) -> f64 {
        self.legs.iter().map(Leg::longest).fold(f64::MAX, f64::min)
    }

    /// How long one swing lasts, in seconds: quicker as it speeds up, quicker backwards, and
    /// short enough that a stride stays within the leg's reach.
    fn step_time(&self) -> f64 {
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
    fn bearable(&self, side: usize, leg: &Leg, at: Vector) -> f64 {
        let [hx, hy, _] = self.target(side, leg, 0.0, 0.0);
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

    /// Where foot `side` (0 left, 1 right) lands if it lands `remaining` seconds from now.
    fn target(&self, side: usize, leg: &Leg, remaining: f64, time: f64) -> Vector {
        let ([fx, fy], [rx, ry]) = self.axes();
        let (forward, right) = self.relative();
        let leads = (side == 0 && right < 0.0) || (side == 1 && right > 0.0);
        let out = if leads { right * time } else { 0.0 };
        let (across, ahead) = (leg.stance[0] + out, leg.stance[1] + forward * time / 2.0);
        let ([x, y, z], [vx, vy]) = (self.at, self.velocity);
        let (east, north) = (
            x + vx * remaining + rx * across + fx * ahead,
            y + vy * remaining + ry * across + fy * ahead,
        );
        let ground = ground_at(self.ground, east, north).unwrap_or(z);
        [east, north, ground + leg.ankle_height]
    }
}

fn ground_at(ground: &dyn Ground, east: f64, north: f64) -> Option<f64> {
    let (east, north) = (
        WorldCoordinate::from_metres(east).ok()?,
        WorldCoordinate::from_metres(north).ok()?,
    );
    let probe = WorldPosition::new(east, north, WorldCoordinate::from_metres(0.0).ok()?);
    ground.ground_under(probe).map(WorldCoordinate::metres)
}

/// Both feet, from tick to tick.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Gait {
    feet: [Foot; 2],
    /// The foot that last landed, so the other steps next.
    last: Option<usize>,
}

impl Gait {
    pub(crate) fn new() -> Gait {
        Gait {
            feet: [Foot::Free; 2],
            last: None,
        }
    }

    /// Both feet off the ground.
    pub(crate) fn lift_all(&mut self) {
        self.feet = [Foot::Free; 2];
        self.last = None;
    }

    /// Where each planted ankle is, left then right.
    pub(crate) fn planted(&self) -> [Option<Vector>; 2] {
        self.feet.map(|foot| match foot {
            Foot::Planted { at, .. } => Some(at),
            _ => None,
        })
    }

    /// This tick's step, `seconds` long: free feet planted under the hips, the swinging foot
    /// carried on and planted when it arrives, and the next foot lifted if it should step.
    pub(crate) fn step(&mut self, stepping: &Stepping, seconds: f64) -> [Placed; 2] {
        let time = stepping.step_time();
        for ((side, foot), leg) in self.feet.iter_mut().enumerate().zip(stepping.legs) {
            if *foot == Foot::Free {
                let at = stepping.target(side, leg, 0.0, 0.0);
                *foot = Foot::Planted {
                    at,
                    heading: stepping.heading,
                };
            }
            if let Foot::Swinging {
                progress,
                time: most,
                ..
            } = foot
            {
                let swing = time.min(*most);
                *progress += seconds / swing;
                if *progress >= 1.0 {
                    *foot = Foot::Planted {
                        at: stepping.target(side, leg, 0.0, swing),
                        heading: stepping.heading,
                    };
                    self.last = Some(side);
                }
            }
        }
        if !self
            .feet
            .iter()
            .any(|foot| matches!(foot, Foot::Swinging { .. }))
        {
            self.lift(stepping, time);
        }
        self.placed(stepping, time)
    }

    /// Lifts the foot that should step next, if any: the other one from the last to land
    /// while moving, else the one furthest from where it should stand.
    fn lift(&mut self, stepping: &Stepping, time: f64) {
        let away = |side: usize| match (self.feet.get(side), stepping.legs.get(side)) {
            (
                Some(Foot::Planted {
                    at: [ax, ay, _], ..
                }),
                Some(leg),
            ) => {
                let [x, y, _] = stepping.target(side, leg, time, time);
                (ax - x).hypot(ay - y)
            }
            _ => 0.0,
        };
        let moving = stepping.speed() > MOVING;
        let furthest = usize::from(away(1) > away(0));
        let next = match self.last {
            Some(last) if moving => 1 - last,
            _ => furthest,
        };
        let lifting = moving || away(next) > SETTLED;
        let other = 1 - next;
        let bearable = match (self.feet.get(other), stepping.legs.get(other)) {
            (Some(Foot::Planted { at, .. }), Some(leg)) => stepping.bearable(other, leg, *at),
            _ => time,
        };
        if let Some(foot) = self.feet.get_mut(next)
            && let Foot::Planted { at, .. } = *foot
            && lifting
        {
            *foot = Foot::Swinging {
                from: at,
                progress: 0.0,
                time: time.min(bearable.max(SHORTEST_STEP)),
            };
        }
    }

    fn placed(&self, stepping: &Stepping, time: f64) -> [Placed; 2] {
        let mut placed = [Placed {
            at: stepping.at,
            heading: stepping.heading,
            planted: false,
        }; 2];
        for (((side, foot), leg), out) in self
            .feet
            .iter()
            .enumerate()
            .zip(stepping.legs)
            .zip(&mut placed)
        {
            match *foot {
                Foot::Planted { at, heading } => {
                    *out = Placed {
                        at,
                        heading,
                        planted: true,
                    };
                }
                Foot::Swinging {
                    from,
                    progress,
                    time: most,
                } => {
                    let swing = time.min(most);
                    let to = stepping.target(side, leg, (1.0 - progress).max(0.0) * swing, swing);
                    out.at = swung(from, to, progress, STEP_LIFT * stepping.leg());
                }
                Foot::Free => {}
            }
        }
        placed
    }
}

/// A swinging foot `progress` of the way from `from` to `to`, lifted in an arc `lift` high.
fn swung(from: Vector, to: Vector, progress: f64, lift: f64) -> Vector {
    let share = progress.clamp(0.0, 1.0);
    let eased = share * share * (3.0 - 2.0 * share);
    let [x, y, z] = from;
    let [tx, ty, tz] = to;
    [
        x + (tx - x) * eased,
        y + (ty - y) * eased,
        z + (tz - z) * eased + libm::sin(std::f64::consts::PI * share) * lift,
    ]
}
