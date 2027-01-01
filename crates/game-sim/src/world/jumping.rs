//! The jump (spec 0184, 4.1 point 2): a push set before take-off by how long it is held, from a
//! hop to the legs' full push, committed in the air, and possible only from the ground or a
//! moment after leaving it. The trial's other styles are here too (point 3, THROWAWAY).

use super::{Creature, JumpStyle};
use crate::motion::Velocity;

/// How long the legs' strength acts in a full push, in seconds: 500 N over half a second is
/// 250 N·s, 3.1 m/s for 80 kg, about half a metre high.
const PUSH_SECONDS: f64 = 0.5;
/// Ticks of holding that reach the full push: a quarter of a second, rounded up.
const FULL_HOLD: u32 = 8;
/// The share of the full push a tap gives: a hop.
const HOP: f64 = 0.4;
/// Ticks after leaving the ground in which a jump still counts.
const GRACE: u32 = 2;
/// What a release keeps of a rise, in the style where it cuts it.
const CUT: f64 = 0.4;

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
}

impl Default for Jump {
    /// Not jumping, on the ground, standing still.
    fn default() -> Self {
        Self {
            held: None,
            airborne: 0,
            cuttable: false,
            takeoff: Velocity::ZERO,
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

/// After a tick: a held jump has been held one tick longer, and the ticks since the ground
/// count on.
pub(super) fn tick(creature: &mut Creature) {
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
    let velocity = motion.velocity;
    motion.velocity =
        Velocity::from_metres_per_second(velocity.x(), velocity.y(), rise).unwrap_or(velocity);
    motion.on_ground = false;
    creature.jump.airborne = GRACE + 1;
    creature.jump.takeoff = velocity.horizontal();
    true
}
