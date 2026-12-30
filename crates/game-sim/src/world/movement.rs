//! The movement model: where an entity stands after one tick of its intent, and what its body
//! pressed against if it couldn't go.
//!
//! This is the swap point from spec 0004's movement seams: `World::step` calls only
//! [`next_stride`], so a physics-backed model can replace what's inside this file.

use super::{
    Contact, Creature, Intent, Terrain,
    body_contact::{self, Pressing},
    world_footing,
};
use crate::{
    spatial::{Direction, WorldDisplacement, WorldDistance, WorldPosition},
    time::SimDuration,
};

/// The least share of the walking speed a slide keeps: below it, the heading was all but
/// straight at the wall, and the body stops (Decision 0130-4 point 5).
const LEAST_SLIDE: f64 = 1e-6;

/// What one tick of its intent comes to for a creature.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Stride {
    /// Where it stands after the tick.
    pub(super) position: WorldPosition,
    /// The solid that refused its move, if one did (Decision 0130-3).
    pub(super) pressed: Option<Contact>,
}

/// One tick of `creature`'s intent: one tick's travel along the horizontal part of its
/// heading, if its body fits there. If its side would overlap solid, it slides along it
/// instead, pressed against it (Decision 0130-4 point 5); where the slide is refused too, or
/// it walked straight at the solid, it stays, still pressed. If its feet find no footing, it
/// stays, pressed against nothing.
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
    let Some(standing) = target(terrain, creature, heading, 1.0) else {
        return stays(None);
    };
    let extent = creature.physique.extent();
    match body_contact::pressed_against(terrain, standing, extent, heading) {
        Some(pressing) => Stride {
            position: slid(terrain, creature, heading, pressing).unwrap_or(creature.position),
            pressed: Some(pressing.contact),
        },
        None => Stride {
            position: standing,
            pressed: None,
        },
    }
}

/// Where `creature` stands after sliding along what `pressing` met: its heading with the part
/// into the solid taken out, at the share of its speed that part leaves. `None` if nothing is
/// left of it, or the body can't stand clear there either.
fn slid(
    terrain: &Terrain,
    creature: &Creature,
    heading: Direction,
    pressing: Pressing,
) -> Option<WorldPosition> {
    let (along, share) = along_wall(heading, pressing.into?)?;
    let standing = target(terrain, creature, along, share)?;
    let extent = creature.physique.extent();
    body_contact::pressed_against(terrain, standing, extent, along)
        .is_none()
        .then_some(standing)
}

/// The horizontal part of `direction`, rescaled to full length: only it moves a body that
/// walks. `None` if it has none.
fn horizontal(direction: Direction) -> Option<Direction> {
    Direction::from_components(direction.x(), direction.y(), 0.0).ok()
}

/// Which way, and at what share of the pace, `heading` slides along a wall lying `into`: the
/// heading with its part into the wall taken out. `None` if all but nothing is left, as when
/// it walked straight at the wall.
fn along_wall(heading: Direction, into: Direction) -> Option<(Direction, f64)> {
    let across = (heading.x() * into.x() + heading.y() * into.y()).max(0.0);
    let (x, y) = (
        heading.x() - across * into.x(),
        heading.y() - across * into.y(),
    );
    let share = x.hypot(y);
    if share < LEAST_SLIDE {
        return None;
    }
    Some((Direction::from_components(x, y, 0.0).ok()?, share))
}

/// Where one tick's walk along `heading`, at `share` of the walking speed, would stand
/// `creature`, or `None` if its feet find no footing there: the step would leave the world,
/// there is no ground within a step, or no headroom above it.
fn target(
    terrain: &Terrain,
    creature: &Creature,
    heading: Direction,
    share: f64,
) -> Option<WorldPosition> {
    let full = creature
        .physique
        .walking_speed
        .distance_in(SimDuration::from_ticks(1));
    let travel = WorldDistance::from_metres(full.metres() * share).ok()?;
    let target = creature
        .position
        .displaced_by(WorldDisplacement::along(heading, travel))
        .ok()?;
    world_footing::fit_at(terrain, target, creature.physique.extent())
}

#[cfg(test)]
#[path = "movement.tests.rs"]
mod tests;
