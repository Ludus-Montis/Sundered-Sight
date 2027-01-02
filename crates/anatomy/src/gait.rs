//! The gait (Decision 0184-7; spec 0184, 4.2 point 9): each foot's next placement planned from
//! the velocity relative to the hips, one foot swinging at a time, so a planted foot never
//! slides. Forward, a foot lands half a stride ahead; sideways the leading foot steps out and
//! the other closes to its hip, never crossing; backwards the steps are quicker and shorter.

use crate::{
    stepping::Stepping,
    tuning::{MOVING, SETTLED, SHORTEST_STEP, STEP_LIFT},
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
                let [x, y] = stepping.spot(side, leg, time, time);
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
                    let [x, y, z] = swung(from, to, progress, STEP_LIFT * stepping.leg());
                    let clear = stepping
                        .under(leg, [x, y])
                        .map(|ground| ground + leg.ankle_height);
                    out.at = [x, y, clear.map_or(z, |clear| z.max(clear))];
                }
                Foot::Free => {}
            }
        }
        placed
    }
}

/// A swinging foot `progress` of the way from `from` to `to`, lifted in an arc `lift` high: it
/// rises early onto higher ground and drops late onto lower, so it clears a step's edge
/// between them without lifting higher than it must.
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
