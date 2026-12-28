// THROWAWAY until 3b.1: content as data (#109) replaces this room written in code.
//! Spec 0003's dungeon room, as the terrain the world is built on.

use game_sim::terrain::{Material, Terrain};
use quantities::spatial::{WorldBounds, WorldCoordinate, WorldDistance, WorldPosition};

/// The fills that make the room, as `(min, max, material)` corners in metres.
///
/// 10 m by 8 m: a soil floor with its top at 0 m, rock walls 1 m thick rising to 2 m, two
/// rock steps (0.5 m and 1 m) in the corner at high X and low Y, and a raised soil bed.
/// Horizontal edges sit on whole metres, so the 1 m tiles' centres are 0.5 m from every side.
const FILLS: [([f64; 3], [f64; 3], Material); 8] = [
    ([0.0, 0.0, -0.5], [10.0, 8.0, 0.0], Material::Soil),
    ([0.0, 0.0, 0.0], [10.0, 1.0, 2.0], Material::Rock),
    ([0.0, 7.0, 0.0], [10.0, 8.0, 2.0], Material::Rock),
    ([0.0, 1.0, 0.0], [1.0, 7.0, 2.0], Material::Rock),
    ([9.0, 1.0, 0.0], [10.0, 7.0, 2.0], Material::Rock),
    ([6.0, 1.0, 0.0], [9.0, 4.0, 0.5], Material::Rock),
    ([7.0, 1.0, 0.0], [9.0, 2.0, 1.0], Material::Rock),
    ([2.0, 5.0, 0.0], [4.0, 6.0, 0.25], Material::Soil),
];

/// The terrain's sample spacing: sight's own (`form::sample_spacing`), so sight sees it, and
/// fine enough that 0.5 m from a side is clear of its rounding.
const TERRAIN_SPACING_METRES: f64 = 0.25;

/// The room's terrain.
///
/// Throwaway until 3b.1: public only so the walk test builds the same world; content as
/// data (#109) replaces it.
///
/// # Panics
/// Never: its spacing and fills are fixed and valid, so a panic is a bug in this file.
#[expect(
    clippy::expect_used,
    reason = "the room's values are fixed and valid, so a failure is a bug in this file; \
              content as data (#109) brings real errors"
)]
pub fn dungeon_room() -> Terrain {
    let distance = WorldDistance::from_metres(TERRAIN_SPACING_METRES).expect("a distance");
    let mut terrain = Terrain::new(distance).expect("the room's terrain spacing is valid");
    for (min, max, material) in FILLS {
        let region = WorldBounds::new(position(min), position(max))
            .expect("the room's fills have ordered corners");
        terrain
            .fill(region, material)
            .expect("the room's fills have volume");
    }
    terrain
}

/// The room's point at `x`, `y`, `z` metres.
#[expect(
    clippy::expect_used,
    reason = "the room's coordinates are fixed and within the world"
)]
pub(crate) fn position([x, y, z]: [f64; 3]) -> WorldPosition {
    let coordinate =
        |metres| WorldCoordinate::from_metres(metres).expect("the room is in the world");
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

#[cfg(test)]
#[path = "room.tests.rs"]
mod tests;
