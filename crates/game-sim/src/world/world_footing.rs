use super::{BodyExtent, Terrain};
use crate::spatial::WorldPosition;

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

#[cfg(test)]
#[path = "world_footing.tests.rs"]
mod tests;
