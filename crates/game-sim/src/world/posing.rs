//! Each step's intended pose (spec 0184, 4.2; Decision 0184-15 point 2): the capsule's motion
//! handed to the creature's poser, with the ground under its planned feet. The actual pose
//! equals it until 4.3 (Decision 0157-2 point 3).

use anatomy::{Ground, Moving};

use super::{Creature, Terrain, jumping, legs};
use crate::spatial::{WorldCoordinate, WorldPosition};

/// The terrain under a planned foot: the highest surface a foot stepping from `at`'s height can
/// stand on, no more than a step above it. A drop deeper than a step is no footing: the foot
/// doesn't reach down for the ground below a ledge (spec 0184, R22).
struct Underfoot<'t> {
    terrain: &'t Terrain,
    step: f64,
}

impl Ground for Underfoot<'_> {
    /// Cost: one column read, O(h log h) in time for `h` stored heights there, and two small
    /// allocations, its heights and its surfaces listed. The gait asks up to four a tick for
    /// each creature, heel and toe of a landing foot and of a swinging one.
    fn ground_under(&self, at: WorldPosition) -> Option<WorldCoordinate> {
        let (lowest, highest) = (at.z.metres() - self.step, at.z.metres() + self.step);
        self.terrain
            .surfaces_at(at.x, at.y)
            .into_iter()
            .map(|surface| surface.elevation)
            .find(|elevation| elevation.metres() <= highest)
            .filter(|elevation| elevation.metres() >= lowest)
    }
}

/// Poses `creature` for the step it just took in `terrain`.
pub(super) fn pose(terrain: &Terrain, creature: &mut Creature) {
    let motion = creature.motion;
    let moving = Moving {
        at: motion.position,
        velocity: motion.velocity,
        acceleration: creature.striven,
        facing: motion.facing,
        look: creature.look,
        on_ground: motion.on_ground,
        running: creature.running,
        charge: jumping::charge(&creature.jump),
        rising: jumping::rising(creature),
    };
    let ground = Underfoot {
        terrain,
        step: creature.physique.capsule.step_height.metres(),
    };
    creature
        .poser
        .next(&creature.body, &moving, &ground, legs::one_tick());
}
