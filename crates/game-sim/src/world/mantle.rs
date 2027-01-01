// THROWAWAY until 4.4's grip (spec 0184, 4.1 point 11; #201): the hands take hold of a ledge
// and the body hauls itself up by its joints then; this stub's fixed reach and time go.
//! Mantling: a body in the air that meets a ledge it is moving towards, its top within reach of
//! its feet, catches it and climbs onto it over a fixed time, taking no control meanwhile.

use super::{
    Creature, Terrain,
    body_contact::{self, Pressing},
    legs,
    tuning::{MANTLE_REACH_SHARE, MANTLE_SECONDS},
    world_footing,
};
use crate::{
    motion::Velocity,
    spatial::{Direction, WorldCoordinate, WorldDisplacement, WorldPosition},
};

/// The share of a climb spent rising to the ledge's top; the rest moves over onto it.
const RISING: f64 = 0.7;

/// A climb under way: from where the ledge was caught onto where the body will stand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Mantle {
    from: WorldPosition,
    onto: WorldPosition,
    done: u32,
    ticks: u32,
}

/// Starts a climb if `creature`, in the air and meaning to move the way into what `pressing`
/// met, can catch that ledge: its top above the feet, within reach, with room to stand on it.
///
/// Cost: one column read at the contact, O(h log h), and a footing check on top.
pub(super) fn catch(terrain: &Terrain, creature: &mut Creature, pressing: Pressing) {
    let (Some(into), Some(towards)) = (pressing.into, legs::intended(&creature.intent)) else {
        return;
    };
    if creature.motion.on_ground || creature.mantle.is_some() || !heads_into(towards, into) {
        return;
    }
    let capsule = creature.physique.capsule;
    let feet = creature.motion.position;
    let reach = feet.z.metres() + MANTLE_REACH_SHARE * capsule.height.metres();
    let at = pressing.contact.at;
    let Some(top) = terrain
        .column(at.x, at.y)
        .surfaces()
        .into_iter()
        .map(|surface| surface.elevation)
        .find(|top| top.metres() > feet.z.metres() && top.metres() <= reach)
    else {
        return;
    };
    let Some(onto) = standing_on(terrain, creature, (feet, into), top) else {
        return;
    };
    creature.mantle = Some(Mantle {
        from: feet,
        onto,
        done: 0,
        ticks: climb_ticks(),
    });
    creature.motion.velocity = Velocity::ZERO;
    creature.motion.mantling = true;
}

/// One tick of a climb under way, if there is one: rising to the ledge's top, then moving over
/// onto it, standing there once done. Whether it took the tick.
pub(super) fn climb(creature: &mut Creature) -> bool {
    let Some(mut mantle) = creature.mantle else {
        return false;
    };
    mantle.done = mantle.done.saturating_add(1);
    let share = f64::from(mantle.done) / f64::from(mantle.ticks.max(1));
    let motion = &mut creature.motion;
    motion.velocity = Velocity::ZERO;
    if mantle.done >= mantle.ticks {
        motion.position = mantle.onto;
        (motion.on_ground, motion.mantling) = (true, false);
        creature.jump.tuck = 0.0;
        creature.mantle = None;
        return true;
    }
    if let Some(now) = between(mantle, share) {
        motion.position = now;
    }
    creature.mantle = Some(mantle);
    true
}

/// Where a climb `share` done has the feet: up, then over.
fn between(mantle: Mantle, share: f64) -> Option<WorldPosition> {
    let (from, onto) = (mantle.from, mantle.onto);
    let up = (share / RISING).min(1.0);
    let over = ((share - RISING) / (1.0 - RISING)).clamp(0.0, 1.0);
    let lerp = |a: f64, b: f64, t: f64| a + (b - a) * t;
    let c = |metres| WorldCoordinate::from_metres(metres).ok();
    Some(WorldPosition::new(
        c(lerp(from.x.metres(), onto.x.metres(), over))?,
        c(lerp(from.y.metres(), onto.y.metres(), over))?,
        c(lerp(from.z.metres(), onto.z.metres(), up))?,
    ))
}

/// Where the body stands once over the ledge's edge: two radii on along `into`, on `top`, if
/// it fits there standing.
fn standing_on(
    terrain: &Terrain,
    creature: &Creature,
    (feet, into): (WorldPosition, Direction),
    top: WorldCoordinate,
) -> Option<WorldPosition> {
    let capsule = creature.physique.capsule;
    let on = 2.0 * capsule.radius.metres();
    let over = feet
        .displaced_by(WorldDisplacement::from_metres(into.x() * on, into.y() * on, 0.0).ok()?)
        .ok()?;
    let extent = capsule.extent(0.0);
    let standing = world_footing::fit_at(terrain, WorldPosition::new(over.x, over.y, top), extent)?;
    body_contact::pressed_against(terrain, standing, extent, into)
        .is_none()
        .then_some(standing)
}

/// Whether moving `towards` heads into solid lying `into`.
fn heads_into(towards: Direction, into: Direction) -> bool {
    towards.x() * into.x() + towards.y() * into.y() > 0.0
}

/// Ticks a climb takes: `MANTLE_SECONDS`, to the nearest tick.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a climb of a second or so is a few dozen ticks, positive"
)]
fn climb_ticks() -> u32 {
    (MANTLE_SECONDS / legs::tick_seconds()).round() as u32
}
