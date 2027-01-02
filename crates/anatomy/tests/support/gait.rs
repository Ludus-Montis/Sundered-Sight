//! A harness for the pose tests: moves a capsule over the ground tick by tick, as the
//! simulation will (spec 0184, 4.2; Decision 0184-15 point 2), and asks a `Poser` for each
//! tick's intended pose. The pose is in the world's axes, from the capsule's feet.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]
#![allow(dead_code, reason = "each test file uses some of the support")]

use anatomy::{Body, Ground, Moving, Poser, Role, Side};
use form::{Placements, Pose};
use quantities::{
    motion::{Acceleration, Velocity},
    spatial::{Direction, Rotation, WorldCoordinate, WorldDisplacement, WorldPosition},
    time::SimDuration,
};

/// One tick: 30 Hz (Decision 0016-1).
pub fn tick() -> SimDuration {
    SimDuration::from_ticks(1)
}

/// Level ground at height 0.
pub struct Flat;

impl Ground for Flat {
    fn ground_under(&self, _at: WorldPosition) -> Option<WorldCoordinate> {
        Some(coordinate(0.0))
    }
}

/// Level ground that rises by `rise` from `from_y` northwards: a step.
pub struct Step {
    pub from_y: f64,
    pub rise: f64,
}

impl Ground for Step {
    fn ground_under(&self, at: WorldPosition) -> Option<WorldCoordinate> {
        let height = if at.y.metres() >= self.from_y {
            self.rise
        } else {
            0.0
        };
        Some(coordinate(height))
    }
}

pub fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).expect("test value is a coordinate")
}

pub fn north() -> Direction {
    Direction::from_components(0.0, 1.0, 0.0).expect("north is a direction")
}

/// What the capsule does in a tick, as a test asks for it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// Its velocity this tick, m/s, (east, north, up).
    pub velocity: (f64, f64, f64),
    /// Where it is told to look, (east, north), if anywhere.
    pub look: Option<(f64, f64)>,
    pub running: bool,
    pub charge: Option<f64>,
    pub rising: Option<f64>,
    pub airborne: bool,
}

/// What came of one tick.
pub struct Tick {
    pub moving: Moving,
    pub pose: Pose,
    pub planted: [Option<WorldPosition>; 2],
}

/// `ticks` ticks from the origin, facing north, each asked for by `input`.
pub fn run(
    body: &Body,
    ground: &impl Ground,
    ticks: usize,
    input: impl FnMut(usize) -> Input,
) -> Vec<Tick> {
    run_with(body, ground, ticks, None, input)
}

/// What the capsule does this tick, as `asked`, at `at`, its velocity changing `from` `to`.
fn moving(asked: &Input, at: WorldPosition, (from, to): (Velocity, Velocity)) -> Moving {
    Moving {
        at,
        velocity: to,
        acceleration: Acceleration::between(from, to, tick()).expect("a tick is time"),
        facing: north(),
        look: asked
            .look
            .map(|(east, north)| Direction::from_components(east, north, 0.0).expect("test look")),
        on_ground: !asked.airborne,
        running: asked.running,
        charge: asked.charge,
        rising: asked.rising,
    }
}

/// As `run`, with the whole-body refinement turned on or off, or left at its default (`None`).
pub fn run_with(
    body: &Body,
    ground: &impl Ground,
    ticks: usize,
    refining: Option<bool>,
    mut input: impl FnMut(usize) -> Input,
) -> Vec<Tick> {
    let mut poser = Poser::new(body);
    if let Some(on) = refining {
        poser.refining(on);
    }
    let (mut at, mut before) = (
        WorldPosition::new(coordinate(0.0), coordinate(0.0), coordinate(0.0)),
        Velocity::ZERO,
    );
    (0..ticks)
        .map(|index| {
            let asked = input(index);
            let (x, y, z) = asked.velocity;
            let velocity = Velocity::from_metres_per_second(x, y, z).expect("test velocity");
            at = at
                .displaced_by(velocity.displacement_in(tick()))
                .expect("the walk stays in the world");
            if !asked.airborne {
                at.z = ground.ground_under(at).expect("there is ground");
            }
            let moving = moving(&asked, at, (before, velocity));
            before = velocity;
            let pose = poser.next(body, &moving, ground, tick()).clone();
            Tick {
                moving,
                pose,
                planted: poser.planted(),
            }
        })
        .collect()
}

pub fn placed(body: &Body, pose: &Pose) -> Placements {
    body.shape().place(pose).expect("the pose fits its body")
}

/// Where a part's joint is in the world this tick.
pub fn joint(body: &Body, tick: &Tick, role: Role) -> WorldPosition {
    let id = body.part(role).expect("the body has the part");
    let placement = placed(body, &tick.pose).get(id).expect("placed");
    tick.moving
        .at
        .displaced_by(placement.at)
        .expect("the part is in the world")
}

pub fn turn(body: &Body, tick: &Tick, role: Role) -> Rotation {
    let id = body.part(role).expect("the body has the part");
    placed(body, &tick.pose).get(id).expect("placed").turn
}

fn unit(x: f64, y: f64, z: f64) -> WorldDisplacement {
    WorldDisplacement::from_metres(x, y, z).expect("test value is a displacement")
}

/// The way a part faces, in degrees east of north, from its turn.
pub fn yaw(turn: Rotation) -> f64 {
    let ahead = turn.apply(unit(0.0, 1.0, 0.0));
    ahead.x_metres().atan2(ahead.y_metres()).to_degrees()
}

/// How far a part's up leans from upright, in degrees, towards (east, north).
pub fn tilt(turn: Rotation) -> (f64, (f64, f64)) {
    let up = turn.apply(unit(0.0, 0.0, 1.0));
    let horizontal = up.x_metres().hypot(up.y_metres());
    (
        horizontal.atan2(up.z_metres()).to_degrees(),
        (up.x_metres(), up.y_metres()),
    )
}

pub fn side_index(side: Side) -> usize {
    match side {
        Side::Left => 0,
        Side::Right => 1,
    }
}
