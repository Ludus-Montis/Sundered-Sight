//! The gait (Decision 0184-7; spec 0184, 4.2 point 9): each foot's next placement planned from
//! the velocity relative to the hips, one foot swinging at a time, so a planted foot never
//! slides. Forward, a foot lands half a stride ahead; sideways the leading foot steps out and
//! the other closes to its hip, never crossing; backwards the steps are quicker and shorter.
//! In unit types (Decision 0184-16).

use quantities::{
    spatial::{Angle, WorldCoordinate, WorldPosition},
    time::TimeSpan,
};

use crate::{
    stepping::Stepping,
    tuning::{MOVING, SETTLED, SHORTEST_STEP, STEP_LIFT},
    vector::{Vector, point, position},
};

/// One foot, from tick to tick.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Foot {
    /// Off the ground.
    Free,
    /// Planted, its ankle at `at` in the world, facing `heading` east of north.
    Planted { at: WorldPosition, heading: Angle },
    /// Swinging from `from`, `progress` of the way to its next spot (a share), in `time` at
    /// most.
    Swinging {
        from: WorldPosition,
        progress: f64,
        time: TimeSpan,
    },
}

/// Where a foot's ankle is this tick, in the world, and the way it faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Placed {
    pub(crate) at: WorldPosition,
    pub(crate) heading: Angle,
    pub(crate) planted: bool,
}

/// Both feet, from tick to tick.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Gait {
    feet: [Foot; 2],
    /// The foot that last landed, so the other steps next.
    last: Option<usize>,
}

/// The other foot of two: 1 for 0, 0 for 1, so a side always indexes `feet` and `legs`.
fn other(side: usize) -> usize {
    1 - side.min(1)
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
    pub(crate) fn planted(&self) -> [Option<WorldPosition>; 2] {
        self.feet.map(|foot| match foot {
            Foot::Planted { at, .. } => Some(at),
            _ => None,
        })
    }

    /// This tick's step, `tick` long: free feet planted under the hips, the swinging foot
    /// carried on and planted when it arrives, and the next foot lifted if it should step.
    pub(crate) fn step(&mut self, stepping: &Stepping, tick: TimeSpan) -> [Placed; 2] {
        let time = stepping.step_time();
        let heading = stepping.heading;
        for ((side, foot), leg) in self.feet.iter_mut().enumerate().zip(stepping.legs) {
            if matches!(foot, Foot::Free) {
                let at = stepping.target(side, leg, TimeSpan::ZERO, TimeSpan::ZERO);
                *foot = Foot::Planted { at, heading };
            }
            if let Foot::Swinging {
                progress,
                time: most,
                ..
            } = foot
            {
                let swing = time.min(*most);
                *progress += tick.share_of(swing);
                if *progress >= 1.0 {
                    let at = stepping.target(side, leg, TimeSpan::ZERO, swing);
                    *foot = Foot::Planted { at, heading };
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

    /// How far planted foot `side` is from where it should stand after a step `time` long, in
    /// metres; none for a foot not planted.
    fn away(&self, stepping: &Stepping, side: usize, time: TimeSpan) -> f64 {
        match (self.feet.get(side), stepping.legs.get(side)) {
            (Some(Foot::Planted { at, .. }), Some(leg)) => {
                let spot = stepping.spot(side, leg, time, time);
                (at.x.metres() - spot.x.metres()).hypot(at.y.metres() - spot.y.metres())
            }
            _ => 0.0,
        }
    }

    /// Lifts the foot that should step next, if any: the other one from the last to land
    /// while moving, else the one furthest from where it should stand.
    fn lift(&mut self, stepping: &Stepping, time: TimeSpan) {
        let moving = stepping.speed().metres_per_second() > MOVING;
        let furthest = usize::from(self.away(stepping, 1, time) > self.away(stepping, 0, time));
        let next = match self.last {
            Some(last) if moving => other(last),
            _ => furthest,
        };
        let lifting = moving || self.away(stepping, next, time) > SETTLED;
        let bearer = other(next);
        let bearable = match (self.feet.get(bearer), stepping.legs.get(bearer)) {
            (Some(Foot::Planted { at, .. }), Some(leg)) => stepping.bearable(bearer, leg, *at),
            _ => Some(time),
        };
        let shortest = TimeSpan::from_seconds(SHORTEST_STEP).unwrap_or(TimeSpan::ZERO);
        let most = bearable.map_or(time, |bearable| time.min(bearable.max(shortest)));
        if let Some(foot) = self.feet.get_mut(next)
            && let Foot::Planted { at, .. } = *foot
            && lifting
        {
            *foot = Foot::Swinging {
                from: at,
                progress: 0.0,
                time: most,
            };
        }
    }

    fn placed(&self, stepping: &Stepping, time: TimeSpan) -> [Placed; 2] {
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
                    let remaining = swing.scaled_by(1.0 - progress);
                    let to = stepping.target(side, leg, remaining, swing);
                    let lift = STEP_LIFT * stepping.leg().metres();
                    let at = swung(point(from), point(to), progress, lift);
                    let at = position(at).unwrap_or(to);
                    out.at = match stepping.under(leg, at) {
                        Some(ground) => cleared(at, ground, leg.ankle_height),
                        None => at,
                    };
                }
                Foot::Free => {}
            }
        }
        placed
    }
}

/// `at`, raised if need be so its ankle stands `ankle` above `ground`.
fn cleared(at: WorldPosition, ground: WorldCoordinate, ankle: f64) -> WorldPosition {
    let clear = WorldCoordinate::from_metres(ground.metres() + ankle).unwrap_or(ground);
    WorldPosition::new(at.x, at.y, if clear > at.z { clear } else { at.z })
}

/// A swinging foot `progress` of the way from `from` to `to`, lifted in an arc `lift` metres
/// high: it rises early onto higher ground and drops late onto lower, so it clears a step's
/// edge between them without lifting higher than it must.
fn swung(from: Vector, to: Vector, progress: f64, lift: f64) -> Vector {
    let share = progress.clamp(0.0, 1.0);
    let eased = share * share * (3.0 - 2.0 * share);
    let [x, y, z] = from;
    let [tx, ty, tz] = to;
    let quarter = std::f64::consts::FRAC_PI_2 * share;
    let climbed = if tz > z {
        libm::sin(quarter)
    } else {
        1.0 - libm::cos(quarter)
    };
    [
        x + (tx - x) * eased,
        y + (ty - y) * eased,
        z + (tz - z) * climbed + libm::sin(std::f64::consts::PI * share) * lift,
    ]
}
