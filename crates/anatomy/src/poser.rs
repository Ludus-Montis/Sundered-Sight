//! The intended pose over time (Decision 0184-11): an exact start each tick from the gait, the
//! lean and the look, then a fixed number of rounds towards balance with the planted feet and
//! every joint's range as hard bounds. Its turns are written into a pose it keeps.

use form::{Placement, Pose};
use quantities::{
    spatial::{Rotation, WorldCoordinate, WorldPosition},
    time::SimDuration,
};

use crate::{
    Body, Ground, Moving,
    gait::Gait,
    refine::{Balancing, imbalance, rebalanced},
    rig::Rig,
    stance::{Footing, Limbs, footing},
    trunk::Trunk,
    tuning::{BALANCED, HIP_TURN, MOVING, PELVIS_CATCH_UP, PELVIS_RISE, REFINING_ROUNDS},
    turns::{pelvis, resolve, want_trunk},
    vector::{Vector, bearing, displacement},
};

/// One creature's pose over time. What it carries from tick to tick: its gait's feet, its
/// lean, its look and its pelvis's height; each tick's pose is made afresh from them, the
/// refinement starting from this tick's exact start, never last tick's pose.
#[derive(Debug, Clone, PartialEq)]
pub struct Poser {
    rig: Rig,
    gait: Gait,
    trunk: Trunk,
    height: Option<f64>,
    /// Whether the whole-body rounds run after the exact start (Decision 0184-11 point 4).
    refining: bool,
    pose: Pose,
    root: Placement,
    /// Each part's turn from its parent, its turn in the world, the world turn wanted of it,
    /// and its joint's place: kept, so a tick allocates nothing.
    turns: Vec<Rotation>,
    world: Vec<Rotation>,
    wanted: Vec<Option<Rotation>>,
    places: Vec<Vector>,
}

/// What this tick's posing holds to, however often it poses.
struct Frame {
    facing: f64,
    hips: f64,
    look: [f64; 2],
    crouch: f64,
    /// The highest the pelvis may be this tick: it rises at a rate.
    ceiling: f64,
}

impl Poser {
    /// A poser for `body`, standing at rest.
    pub fn new(body: &Body) -> Poser {
        let parts = body.shape().parts().len();
        let pose = body.rest();
        Poser {
            rig: body.rig(),
            gait: Gait::new(),
            trunk: Trunk::new(),
            height: None,
            refining: true,
            root: pose.root(),
            pose,
            turns: vec![Rotation::IDENTITY; parts.saturating_sub(1)],
            world: vec![Rotation::IDENTITY; parts],
            wanted: vec![None; parts],
            places: Vec::with_capacity(parts),
        }
    }

    /// The pose the last tick made, or the rest pose before the first.
    pub fn pose(&self) -> &Pose {
        &self.pose
    }

    /// Turns the whole-body refinement on or off, leaving the exact start; on by default.
    pub fn refining(&mut self, on: bool) {
        self.refining = on;
    }

    /// Where each foot's ankle is planted, left then right; `None` for a foot off the ground.
    pub fn planted(&self) -> [Option<WorldPosition>; 2] {
        self.gait.planted().map(|at| {
            let [x, y, z] = at?;
            let coordinate = |metres| WorldCoordinate::from_metres(metres).ok();
            Some(WorldPosition::new(
                coordinate(x)?,
                coordinate(y)?,
                coordinate(z)?,
            ))
        })
    }

    /// The intended pose this tick, `tick` long, for `body` moving as `moving` says over
    /// `ground`: in the world's axes, from the capsule's feet. A poser made for another body
    /// starts afresh. Costs the exact start and `REFINING_ROUNDS` posings, each linear in the
    /// parts.
    pub fn next(
        &mut self,
        body: &Body,
        moving: &Moving,
        ground: &impl Ground,
        tick: SimDuration,
    ) -> &Pose {
        if self.world.len() != body.shape().parts().len() {
            *self = Poser::new(body);
        }
        let seconds = tick.seconds();
        let crouch = match (moving.on_ground, moving.charge) {
            (true, Some(charge)) => charge.clamp(0.0, 1.0).sqrt(),
            _ => 0.0,
        };
        let lean = self.trunk.lean(moving, crouch, seconds);
        let facing = bearing(moving.facing.x(), moving.facing.y());
        let frame = Frame {
            facing,
            hips: facing + self.hip_turn(moving, facing),
            look: self.trunk.look(&self.rig, moving, seconds),
            crouch,
            ceiling: self.height.map_or(f64::MAX, |height| {
                let rate = PELVIS_RISE.max((self.rig.standing - height) / PELVIS_CATCH_UP);
                height + rate * seconds
            }),
        };
        let footing = footing(
            &self.rig,
            &mut self.gait,
            moving,
            ground,
            (frame.hips, seconds),
        );
        let mut height = self.shape(&footing, &frame, lean, false);
        if self.refining {
            let acceleration = [moving.acceleration.x(), moving.acceleration.y()];
            let lean = self.balance(&footing, &frame, (lean, height), acceleration);
            height = self.shape(&footing, &frame, lean, true);
        }
        self.height = Some(height);
        if self.pose.set(self.root, &self.turns).is_err() {
            self.pose = Pose::new(self.root, self.turns.clone());
        }
        &self.pose
    }

    /// The rounds towards balance on the ground: the lean moved each round to answer the
    /// imbalance the last posing left, within the most the body leans. Returns the lean.
    fn balance(
        &mut self,
        footing: &Footing,
        frame: &Frame,
        (mut lean, mut height): ([f64; 2], f64),
        acceleration: [f64; 2],
    ) -> [f64; 2] {
        if !matches!(footing, Footing::Ground { .. }) {
            return lean;
        }
        let balancing = Balancing { acceleration };
        for _ in 0..REFINING_ROUNDS {
            let places = (self.world.as_slice(), &mut self.places);
            let [east, north] = imbalance(&self.rig, places, height, &balancing);
            if east.hypot(north) < BALANCED {
                break;
            }
            lean = rebalanced(lean, [east, north]);
            height = self.shape(footing, frame, lean, false);
        }
        lean
    }

    /// Poses every part for `lean`: the trunk and look, then the legs and arms on `footing`;
    /// `within`, every joint the rig limits held to its range. Returns the pelvis's height.
    fn shape(&mut self, footing: &Footing, frame: &Frame, lean: [f64; 2], within: bool) -> f64 {
        let pelvis = pelvis(frame.hips, lean);
        self.wanted.fill(None);
        self.turns.fill(Rotation::IDENTITY);
        want_trunk(
            &self.rig,
            &mut self.wanted,
            (pelvis, frame.facing),
            lean,
            frame.look,
        );
        let height = Limbs {
            rig: &self.rig,
            wanted: &mut self.wanted,
            turns: &mut self.turns,
        }
        .pose(footing, (pelvis, frame.hips), (frame.crouch, frame.ceiling));
        resolve(
            &self.rig,
            &self.wanted,
            (&mut self.turns, &mut self.world),
            (pelvis, within),
        );
        self.root = Placement {
            at: displacement([0.0, 0.0, height]),
            turn: pelvis,
        };
        height
    }

    /// How far the hips turn from the facing towards a diagonal move, in radians: most at 45°,
    /// none straight ahead, behind or sideways, within the spine's twist.
    fn hip_turn(&self, moving: &Moving, facing: f64) -> f64 {
        let (east, north) = (moving.velocity.x(), moving.velocity.y());
        if east.hypot(north) <= MOVING {
            return 0.0;
        }
        let way = bearing(east, north) - facing;
        let most = HIP_TURN.to_radians().min(self.rig.spine_twist);
        most * libm::sin(2.0 * way)
    }
}
