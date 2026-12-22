//! The movement model: where an entity stands after one tick of its intent.
//!
//! This is the swap point from spec 0004's movement seams: `World::step` calls only
//! [`next_position`], so a physics-backed model can replace what's inside this file.

use super::{Creature, Intent, Terrain, world_footing};
use crate::{
    spatial::{Direction, WorldDisplacement, WorldPosition},
    time::SimDuration,
};

/// Where `creature` stands after one tick of its intent: one tick's travel along the
/// horizontal part of its heading, if its body fits there; otherwise where it already is.
pub(super) fn next_position(terrain: &Terrain, creature: &Creature) -> WorldPosition {
    match creature.intent {
        Intent::Stand => creature.position,
        Intent::Move(direction) => moved(terrain, creature, direction).unwrap_or(creature.position),
    }
}

/// Where one tick's move along `direction` takes `creature`, or `None` if it can't go:
/// the heading has no horizontal part, the step would leave the world, or the body doesn't
/// fit at the target (no ground within reach, or no headroom).
fn moved(terrain: &Terrain, creature: &Creature, direction: Direction) -> Option<WorldPosition> {
    // Only the horizontal part moves a body that walks; rescaled, it walks at full speed.
    let heading = Direction::from_components(direction.x(), direction.y(), 0.0).ok()?;
    let travel = creature
        .physique
        .walking_speed
        .distance_in(SimDuration::from_ticks(1));
    let target = creature
        .position
        .displaced_by(WorldDisplacement::along(heading, travel))
        .ok()?;
    world_footing::fit_at(terrain, target, creature.physique.extent())
}

#[cfg(test)]
#[path = "movement.tests.rs"]
mod tests;
