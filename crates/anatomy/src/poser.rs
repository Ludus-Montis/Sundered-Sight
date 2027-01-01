//! The intended pose over time (Decision 0184-11): an exact start each tick from the gait, the
//! lean and the look. Its turns are written into a pose it keeps, so a tick allocates nothing.

use form::{PartId, Placement, Pose};
use quantities::{
    spatial::{Rotation, WorldCoordinate, WorldPosition},
    time::SimDuration,
};

use crate::{
    Body, Ground, Moving,
    gait::Gait,
    rig::Rig,
    stance::Stance,
    trunk::Trunk,
    tuning::{HIP_TURN, MOVING, PELVIS_LEAN},
    vector::{about, bearing, displacement, heading, tilt},
};

/// One creature's pose over time. What it carries from tick to tick: its gait's feet, its
/// lean, its look and its pelvis's height; each tick's pose is made afresh from them.
#[derive(Debug, Clone, PartialEq)]
pub struct Poser {
    rig: Rig,
    gait: Gait,
    trunk: Trunk,
    height: Option<f64>,
    pose: Pose,
    /// Each part's turn from its parent, its turn in the world, and the world turn wanted of it.
    turns: Vec<Rotation>,
    world: Vec<Rotation>,
    wanted: Vec<Option<Rotation>>,
}

impl Poser {
    /// A poser for `body`, standing at rest.
    pub fn new(body: &Body) -> Poser {
        let parts = body.shape().parts().len();
        Poser {
            rig: Rig::of(body),
            gait: Gait::new(),
            trunk: Trunk::new(),
            height: None,
            pose: body.rest(),
            turns: vec![Rotation::IDENTITY; parts.saturating_sub(1)],
            world: vec![Rotation::IDENTITY; parts],
            wanted: vec![None; parts],
        }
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
    /// starts afresh.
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
        let look = self.trunk.look(&self.rig, moving, seconds);
        let facing = bearing(moving.facing.x(), moving.facing.y());
        let hips = facing + self.hip_turn(moving, facing);
        let [east, north] = lean;
        let pelvis = heading(hips).then(tilt([east * PELVIS_LEAN, north * PELVIS_LEAN]));
        self.wanted.fill(None);
        self.turns.fill(Rotation::IDENTITY);
        self.want_trunk(pelvis, facing, lean, look);
        let mut stance = Stance {
            rig: &self.rig,
            gait: &mut self.gait,
            wanted: &mut self.wanted,
            turns: &mut self.turns,
        };
        let height = stance.legs(
            moving,
            ground,
            (pelvis, hips),
            (crouch, self.height),
            seconds,
        );
        self.height = Some(height);
        self.resolve(pelvis);
        let root = Placement {
            at: displacement([0.0, 0.0, height]),
            turn: pelvis,
        };
        if self.pose.set(root, &self.turns).is_err() {
            self.pose = Pose::new(root, self.turns.clone());
        }
        &self.pose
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

    /// The spine shares the lean and the look's turn from the pelvis to the chest; the neck
    /// and head keep the head on the look; the arms hang, swung later by the legs.
    fn want_trunk(&mut self, pelvis: Rotation, facing: f64, lean: [f64; 2], look: [f64; 2]) {
        let [right, up] = look;
        let spine = (right.abs() - self.rig.turning).max(0.0).copysign(right);
        let chest = heading(facing + spine).then(tilt(lean));
        let count = self.rig.spine.len();
        for (index, &part) in self.rig.spine.iter().enumerate() {
            #[expect(clippy::cast_precision_loss, reason = "a spine is a few parts")]
            let share = (index + 1) as f64 / count as f64;
            want(&mut self.wanted, part, pelvis.towards(chest, share));
        }
        let head = about([1.0, 0.0, 0.0], up).then(heading(facing + right));
        if let Some(neck) = self.rig.neck {
            want(&mut self.wanted, neck, chest.towards(head, 0.5));
        }
        if let Some(part) = self.rig.head {
            want(&mut self.wanted, part, head);
        }
    }

    /// Every part's turn from its parent: a wanted world turn made relative, or its own turn
    /// carried down from its parent. Linear in the parts.
    fn resolve(&mut self, root: Rotation) {
        if let Some(first) = self.world.first_mut() {
            *first = root;
        }
        for index in 1..self.world.len() {
            let parent = self
                .rig
                .parents
                .get(index)
                .copied()
                .flatten()
                .and_then(|parent| self.world.get(parent).copied())
                .unwrap_or(root);
            let wanted = self.wanted.get(index).copied().flatten();
            let (Some(turn), Some(world)) =
                (self.turns.get_mut(index - 1), self.world.get_mut(index))
            else {
                continue;
            };
            if let Some(wanted) = wanted {
                *turn = wanted.then(parent.inverse());
                *world = wanted;
            } else {
                *world = turn.then(parent);
            }
        }
    }
}

/// Asks for `part` to be turned `turn` in the world.
pub(crate) fn want(wanted: &mut [Option<Rotation>], part: PartId, turn: Rotation) {
    if let Some(slot) = wanted.get_mut(part.index()) {
        *slot = Some(turn);
    }
}

/// Sets `part`'s turn from its parent.
pub(crate) fn relative(turns: &mut [Rotation], part: PartId, turn: Rotation) {
    if let Some(slot) = part
        .index()
        .checked_sub(1)
        .and_then(|index| turns.get_mut(index))
    {
        *slot = turn;
    }
}
