//! The movement model: where an entity stands after one tick of its intent, and what its body
//! pressed against if it couldn't go.
//!
//! This is the swap point from spec 0004's movement seams: `World::step` calls only
//! [`next_stride`], so a physics-backed model can replace what's inside this file.

use super::{Contact, Creature, Intent, Terrain, body_contact, world_footing};
use crate::{
    spatial::{Direction, WorldDisplacement, WorldPosition},
    time::SimDuration,
};

/// What one tick of its intent comes to for a creature.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Stride {
    /// Where it stands after the tick.
    pub(super) position: WorldPosition,
    /// The solid that refused its move, if one did (Decision 0130-3).
    pub(super) pressed: Option<Contact>,
}

/// One tick of `creature`'s intent: one tick's travel along the horizontal part of its
/// heading, if its body fits there; otherwise it stays where it is, pressed against the solid
/// its side would overlap, if that is what stopped it.
pub(super) fn next_stride(terrain: &Terrain, creature: &Creature) -> Stride {
    let stays = |pressed| Stride {
        position: creature.position,
        pressed,
    };
    let Intent::Move(direction) = creature.intent else {
        return stays(None);
    };
    let Some(heading) = horizontal(direction) else {
        return stays(None);
    };
    let Some(standing) = target(terrain, creature, heading) else {
        return stays(None);
    };
    let extent = creature.physique.extent();
    match body_contact::pressed_against(terrain, standing, extent, heading) {
        Some(pressed) => stays(Some(pressed)),
        None => Stride {
            position: standing,
            pressed: None,
        },
    }
}

/// The horizontal part of `direction`, rescaled to full length: only it moves a body that
/// walks. `None` if it has none.
fn horizontal(direction: Direction) -> Option<Direction> {
    Direction::from_components(direction.x(), direction.y(), 0.0).ok()
}

/// Where one tick's walk along `heading` would stand `creature`, or `None` if its feet find no
/// footing there: the step would leave the world, there is no ground within a step, or no
/// headroom above it.
fn target(terrain: &Terrain, creature: &Creature, heading: Direction) -> Option<WorldPosition> {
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
