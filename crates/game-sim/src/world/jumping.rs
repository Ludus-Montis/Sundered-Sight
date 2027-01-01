//! The jump (spec 0184, 4.1 point 2): a push set before take-off by how long it is held, from a
//! hop to the legs' full push, committed in the air, and possible only from the ground or a
//! moment after leaving it; the legs tuck up in the air and stretch again once down (point
//! 10). The trial's other styles are here too (point 3, THROWAWAY). Its numbers are in
//! [`tuning`](super::tuning).

use super::{
    Creature, JumpStyle, Physique, Terrain,
    airborne::GRAVITY,
    legs,
    tuning::{CUT, FULL_HOLD, GRACE, HOP, LEG_SHARE, PUSH_SECONDS, TUCK_SHARE},
};
use crate::{motion::Velocity, spatial::WorldCoordinate};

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
    /// How far its legs are tucked up now, in metres: its feet that much higher, its head
    /// where it was (THROWAWAY until 4.2's legs, point 10).
    pub(super) tuck: f64,
    /// How far this jump tucks them, at most.
    tuck_to: f64,
    /// How fast they tuck, in metres a second: fully tucked at the rise's peak.
    tuck_rate: f64,
}

impl Default for Jump {
    /// Not jumping, on the ground, standing still.
    fn default() -> Self {
        Self {
            held: None,
            airborne: 0,
            cuttable: false,
            takeoff: Velocity::ZERO,
            tuck: 0.0,
            tuck_to: 0.0,
            tuck_rate: 0.0,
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
/// on, and the legs tuck in the air or stretch on the ground.
pub(super) fn tick(terrain: &Terrain, creature: &mut Creature) {
    if creature.motion.on_ground {
        stretch(terrain, creature);
    } else {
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
    let push = physique.strength.newtons() * PUSH_SECONDS * share;
    let rise = push / physique.capsule.mass.kilograms();
    creature.jump.tuck_to = full_tuck(physique) * share;
    // The rise peaks after rise / g seconds: the legs are fully up by then.
    creature.jump.tuck_rate = creature.jump.tuck_to * GRAVITY / rise.max(f64::MIN_POSITIVE);
    let velocity = motion.velocity;
    motion.velocity =
        Velocity::from_metres_per_second(velocity.x(), velocity.y(), rise).unwrap_or(velocity);
    motion.on_ground = false;
    creature.jump.airborne = GRACE + 1;
    creature.jump.takeoff = velocity.horizontal();
    true
}

/// How high a full jump lifts `physique`'s feet, in metres: the centre's rise under gravity,
/// and the legs' full tuck.
pub(super) fn clearance(physique: &Physique) -> f64 {
    let speed = physique.strength.newtons() * PUSH_SECONDS / physique.capsule.mass.kilograms();
    speed * speed / (2.0 * GRAVITY) + full_tuck(physique)
}

// THROWAWAY until 4.2's legs (point 10): they tuck and stretch by their joints then.
/// How far a full jump tucks `physique`'s legs, in metres.
fn full_tuck(physique: &Physique) -> f64 {
    TUCK_SHARE * LEG_SHARE * physique.capsule.height.metres()
}

/// One tick of tucking in the air: the feet come up towards this jump's tuck at its rate; the
/// head stays, so the body only shrinks from below.
fn tuck(creature: &mut Creature) {
    let jump = &mut creature.jump;
    let tuck = (jump.tuck + jump.tuck_rate * legs::tick_seconds()).min(jump.tuck_to);
    let feet = &mut creature.motion.position;
    if let Ok(z) = WorldCoordinate::from_metres(feet.z.metres() + tuck - jump.tuck) {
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
    jump.tuck_to = 0.0;
    if jump.tuck <= 0.0 {
        return;
    }
    let feet = creature.motion.position;
    let head = feet.z.metres() + creature.physique.capsule.height.metres();
    let (Ok(from), Ok(to)) = (
        WorldCoordinate::from_metres(head - jump.tuck),
        WorldCoordinate::from_metres(head),
    ) else {
        return;
    };
    if terrain.column(feet.x, feet.y).is_clear(from, to) {
        jump.tuck = 0.0;
    }
}
