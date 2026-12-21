use super::{BodyExtent, Terrain, WorldPosition};

/// Where a body with `extent` fits near `near`: on the highest surface at its X/Y within its
/// step height, up or down, with room for its height above it. `None` if it fits nowhere there.
///
/// Cost: `surfaces_at` and `is_clear` each read the terrain column at `near`'s X/Y, so this
/// is O(h log h) in time and O(h) in space for `h` stored heights there. Spawning calls it
/// once; `World::step` once per moving creature per tick, so a tick costs O(n · h log h).
pub(super) fn fit_at(
    terrain: &Terrain,
    near: WorldPosition,
    extent: BodyExtent,
) -> Option<WorldPosition> {
    let standing = terrain
        .surfaces_at(near.x, near.y)
        .into_iter()
        .map(|surface| WorldPosition::new(near.x, near.y, surface.elevation))
        .find(|&standing| near.distance_to(standing) <= extent.step_height)?;
    let head = standing.z.offset_by(extent.height.metres()).ok()?;
    terrain
        .is_clear(near.x, near.y, standing.z, head)
        .then_some(standing)
}

#[cfg(test)]
#[path = "world_footing.tests.rs"]
mod tests;
