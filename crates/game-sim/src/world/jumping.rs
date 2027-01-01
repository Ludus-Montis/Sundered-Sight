//! The jump (spec 0184, 4.1 point 2): a push set before take-off by how long it is held, from a
//! hop to the legs' full push, committed in the air, and possible only from the ground or a
//! moment after leaving it; the legs tuck up in the air and stretch again once down (point
//! 10). The trial's other styles are here too (point 3, THROWAWAY). Its numbers are in
//! [`tuning`](super::tuning).

use super::{
    Creature, JumpStyle, Physique, Terrain,
    airborne::GRAVITY,
    tuning::{CUT, FULL_HOLD, GRACE, HOP, PUSH_TIME},
};
use crate::{motion::Velocity, spatial::WorldDistance};

/// What a creature's jump is doing, kept between ticks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Jump {
    /// Ticks the jump has been held, while it is.
    held: Option<u32>,
    /// Ticks since it was last on the ground.
    pub(super) airborne: u32,
    /// Whether a release can still cut its rise (that style only).
    cuttable: bool,
    /// Its horizontal velocity when it left the ground: what steering in the air works from.
    pub(super) takeoff: Velocity,
    /// How far its legs are tucked up now: its feet that much higher, its head where it was.
    pub(super) tuck: WorldDistance,
    /// How far this jump tucks them, at most.
    tuck_to: WorldDistance,
    /// Its velocity as it launched: how much of the rise is spent says how far the legs are up.
    launched: Velocity,
}

impl Default for Jump {
    /// Not jumping, on the ground, standing still.
    fn default() -> Self {
        Self {
            held: None,
            airborne: 0,
            cuttable: false,
            takeoff: Velocity::ZERO,
            tuck: WorldDistance::ZERO,
            tuck_to: WorldDistance::ZERO,
            launched: Velocity::ZERO,
        }
    }
}

/// The press of a jump: holding starts, or, in the trial's other styles, a full jump launches.
pub(super) fn press(creature: &mut Creature) {
    match creature.trial.jump {
        JumpStyle::SetBeforeTakeOff => creature.jump.held = Some(0),
        JumpStyle::ReleaseCutsRise => {
            if launch(creature, 1.0) {
                creature.jump.cuttable = true;
            }
        }
        JumpStyle::Fixed => {
            launch(creature, 1.0);
        }
    }
}

/// The release of a jump: it launches with the push its hold set, or cuts a rise.
pub(super) fn release(creature: &mut Creature) {
    match creature.trial.jump {
        JumpStyle::SetBeforeTakeOff => {
            if let Some(held) = creature.jump.held.take() {
                let share = f64::from(held.min(FULL_HOLD)) / f64::from(FULL_HOLD);
                launch(creature, HOP + (1.0 - HOP) * share);
            }
        }
        JumpStyle::ReleaseCutsRise => {
            let velocity = creature.motion.velocity;
            if creature.jump.cuttable && velocity.z() > 0.0 {
                creature.motion.velocity = Velocity::from_metres_per_second(
                    velocity.x(),
                    velocity.y(),
                    velocity.z() * CUT,
                )
                .unwrap_or(velocity);
            }
            creature.jump.cuttable = false;
        }
        JumpStyle::Fixed => {}
    }
}

/// After a tick: a held jump has been held one tick longer, the ticks since the ground count
/// on, and the legs tuck in the air, unless a climb has them, or stretch on the ground.
pub(super) fn tick(terrain: &Terrain, creature: &mut Creature) {
    if creature.motion.on_ground {
        stretch(terrain, creature);
    } else if creature.mantle.is_none() {
        // A climb holds the legs where the catch found them: it starts from there.
        tuck(creature);
    }
    let jump = &mut creature.jump;
    jump.held = jump.held.map(|ticks| ticks.saturating_add(1));
    if creature.motion.on_ground {
        jump.airborne = 0;
        jump.cuttable = false;
        jump.takeoff = creature.motion.velocity.horizontal();
    } else {
        jump.airborne = jump.airborne.saturating_add(1);
    }
}

/// Launches `creature` with `share` of its legs' full push, if it is on the ground or left it
/// within the grace ticks, not rising: its vertical velocity becomes the push over its mass.
/// Whether it launched.
fn launch(creature: &mut Creature, share: f64) -> bool {
    let motion = &mut creature.motion;
    let can = motion.on_ground || (creature.jump.airborne <= GRACE && motion.velocity.z() <= 0.0);
    if !can {
        return false;
    }
    let physique = &creature.physique;
    let push = physique.strength.newtons() * PUSH_TIME.seconds() * share;
    let rise = push / physique.capsule.mass.kilograms();
    creature.jump.tuck_to = full_tuck(physique).scaled_by(share);
    let velocity = motion.velocity;
    motion.velocity =
        Velocity::from_metres_per_second(velocity.x(), velocity.y(), rise).unwrap_or(velocity);
    creature.jump.launched = motion.velocity;
    motion.on_ground = false;
    creature.jump.airborne = GRACE + 1;
    creature.jump.takeoff = velocity.horizontal();
    true
}

/// How high a full jump lifts `physique`'s feet: the centre's rise under gravity, and the
/// legs' full tuck.
pub(super) fn clearance(physique: &Physique) -> WorldDistance {
    let speed =
        physique.strength.newtons() * PUSH_TIME.seconds() / physique.capsule.mass.kilograms();
    let rise = speed * speed / (2.0 * GRAVITY);
    // Finite and not negative for any body, whose strength, push time and mass are checked
    // quantities: the fallback is never taken.
    WorldDistance::from_metres(rise + full_tuck(physique).metres()).unwrap_or(WorldDistance::MAX)
}

/// How far a full jump tucks `physique`'s legs: its body's tuck (spec 0184, 4.2).
fn full_tuck(physique: &Physique) -> WorldDistance {
    physique.tuck
}

/// How far a held jump is charged, 0 to 1, while it is held (spec 0184, 4.2 point 11).
pub(super) fn charge(jump: &Jump) -> Option<f64> {
    jump.held
        .map(|held| f64::from(held.min(FULL_HOLD)) / f64::from(FULL_HOLD))
}

/// How far into its tuck a rising body's legs are, 0 to 1; `None` on the ground.
pub(super) fn rising(creature: &Creature) -> Option<f64> {
    let full = creature.physique.tuck.metres();
    (!creature.motion.on_ground && full > 0.0)
        .then(|| (creature.jump.tuck.metres() / full).min(1.0))
}

/// One tick of tucking in the air: the legs come up as the launch's rise is spent, fully at
/// its peak, towards this jump's tuck; the feet rise by what is new, the head stays, so the
/// body only shrinks from below. At the world's upper limit, the feet stay.
fn tuck(creature: &mut Creature) {
    let jump = &mut creature.jump;
    let rise = jump.launched.z();
    let spent = if rise > 0.0 {
        1.0 - creature.motion.velocity.z() / rise
    } else {
        1.0
    };
    let tuck = jump.tuck_to.scaled_by(spent.min(1.0));
    if tuck <= jump.tuck {
        return;
    }
    let feet = &mut creature.motion.position;
    if let Ok(z) = feet.z.raise_by(tuck.less(jump.tuck)) {
        feet.z = z;
        jump.tuck = tuck;
    }
}

/// On the ground, tucked legs stretch out again, the feet where they stand and the head
/// rising, once there is room above it; under a low ceiling they stay tucked.
///
/// Cost: one column read while tucked, O(h log h); nothing once stretched.
fn stretch(terrain: &Terrain, creature: &mut Creature) {
    let jump = &mut creature.jump;
    jump.tuck_to = WorldDistance::ZERO;
    if jump.tuck <= WorldDistance::ZERO {
        return;
    }
    let feet = creature.motion.position;
    let Ok(head) = feet.z.raise_by(creature.physique.capsule.height) else {
        return;
    };
    let Ok(tucked) = head.lower_by(jump.tuck) else {
        return;
    };
    if terrain.column(feet.x, feet.y).is_clear(tucked, head) {
        jump.tuck = WorldDistance::ZERO;
    }
}
