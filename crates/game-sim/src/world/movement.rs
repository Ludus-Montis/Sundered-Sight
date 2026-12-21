//! The movement model: where an entity stands after one tick of its intent.
//!
//! This is the swap point from spec 0004's movement seams: `World::step` calls only
//! [`next_position`], so a physics-backed model can replace what's inside this file.

use super::{Character, Intent, SimDuration, Terrain, WorldPosition, world_footing};
use crate::spatial::{Direction, WorldDisplacement};

/// Where `character` stands after one tick of its intent: one tick's travel along the
/// horizontal part of its heading, if its body fits there; otherwise where it already is.
pub(super) fn next_position(terrain: &Terrain, character: &Character) -> WorldPosition {
    match character.intent {
        Intent::Stand => character.position,
        Intent::Move(direction) => {
            moved(terrain, character, direction).unwrap_or(character.position)
        }
    }
}

/// Where one tick's move along `direction` takes `character`, or `None` if it can't go:
/// the heading has no horizontal part, the step would leave the world, or the body doesn't
/// fit at the target (no ground within reach, or no headroom).
fn moved(terrain: &Terrain, character: &Character, direction: Direction) -> Option<WorldPosition> {
    // Only the horizontal part moves a body that walks; rescaled, it walks at full speed.
    let heading = Direction::from_components(direction.x(), direction.y(), 0.0).ok()?;
    let travel = character
        .physique
        .walking_speed
        .distance_in(SimDuration::from_ticks(1));
    let target = character
        .position
        .displaced_by(WorldDisplacement::along(heading, travel))
        .ok()?;
    world_footing::fit_at(terrain, target, character.physique.extent())
}

#[cfg(test)]
#[path = "movement.tests.rs"]
mod tests;
