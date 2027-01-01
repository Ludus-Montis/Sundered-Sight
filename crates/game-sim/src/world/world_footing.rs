use super::{BodyExtent, Terrain, body_contact};
use crate::spatial::{Direction, WorldCoordinate, WorldPosition};

/// How near a surface feet must be to stand on it: rounding, not a gap.
const ON_SURFACE: f64 = 1e-9;

/// Where a body with `extent` fits near `near`: on the highest surface at its X/Y within its
/// step height, up or down, with room for its height above it. `None` if it fits nowhere there.
///
/// Cost: reads the terrain column at `near`'s X/Y once, O(h log h) in time and O(h) in
/// space for `h` stored heights there. Spawning calls it once; `World::step` once per
/// moving creature per tick, so a tick costs O(n · h log h).
pub(super) fn fit_at(
    terrain: &Terrain,
    near: WorldPosition,
    extent: BodyExtent,
) -> Option<WorldPosition> {
    let column = terrain.column(near.x, near.y);
    let standing = column
        .surfaces()
        .into_iter()
        .map(|surface| WorldPosition::new(near.x, near.y, surface.elevation))
        .find(|&standing| near.distance_to(standing) <= extent.step_height)?;
    let head = standing.z.raise_by(extent.height).ok()?;
    column.is_clear(standing.z, head).then_some(standing)
}

/// Whether a body with `extent` fits at `feet` without overlapping solid: its column open
/// from its feet to its head, and its side clear all round (spec 0184, 4.1 point 1; #57).
///
/// Cost: one column read, O(h log h), and the side probe's constant number of samples.
pub(super) fn fits_free(terrain: &Terrain, feet: WorldPosition, extent: BodyExtent) -> bool {
    let Ok(head) = feet.z.raise_by(extent.height) else {
        return false;
    };
    let Ok(any_way) = Direction::from_components(1.0, 0.0, 0.0) else {
        return false;
    };
    terrain.column(feet.x, feet.y).is_clear(feet.z, head)
        && body_contact::pressed_against(terrain, feet, extent, any_way).is_none()
}

/// Whether `feet` stand on a surface: a top of solid terrain right where they are.
///
/// Cost: one column read, O(h log h).
pub(super) fn on_surface(terrain: &Terrain, feet: WorldPosition) -> bool {
    terrain
        .column(feet.x, feet.y)
        .surfaces()
        .iter()
        .any(|surface| (surface.elevation.metres() - feet.z.metres()).abs() <= ON_SURFACE)
}

/// The highest surface whose top lies from `low` up to `high` at `feet`'s X/Y: where a body
/// falling from `high` to `low` lands. Every surface between counts, however thin, so a fall
/// of any speed never passes through a floor (spec 0184, 4.1 R4).
///
/// Cost: one column read, O(h log h).
pub(super) fn landing(
    terrain: &Terrain,
    feet: WorldPosition,
    (low, high): (f64, f64),
) -> Option<WorldCoordinate> {
    terrain
        .column(feet.x, feet.y)
        .surfaces()
        .into_iter()
        .map(|surface| surface.elevation)
        .find(|top| (low..=high + ON_SURFACE).contains(&top.metres()))
}

#[cfg(test)]
#[path = "world_footing.tests.rs"]
mod tests;
