use super::{ColumnGrid, Shading};
use game_sim::terrain::{Material, Terrain};
use quantities::spatial::{WorldBounds, WorldCoordinate, WorldDistance, WorldPosition};

/// A small dungeon room: its terrain, the columns to draw, and how to shade them.
pub struct Room {
    pub terrain: Terrain,
    pub grid: ColumnGrid,
    pub shading: Shading,
}

/// The fills that make the room, as `(min, max, material)` corners in metres.
///
/// 10 m by 8 m: a soil floor with its top at 0 m, rock walls 1 m thick rising to 2 m, two
/// rock steps (0.5 m and 1 m) in the corner at high X and low Y, and a raised soil bed.
/// Horizontal edges sit on whole metres, so the 1 m columns' centres are 0.5 m from every side.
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

/// The terrain's sample spacing: fine enough that 0.5 m from a side is clear of its rounding.
const TERRAIN_SPACING_METRES: f64 = 0.25;

/// Builds the room. Its values are fixed and valid, so a failure is a bug in this file.
pub fn dungeon_room() -> Room {
    let mut terrain = Terrain::new(distance(TERRAIN_SPACING_METRES))
        .expect("the room's terrain spacing is valid");
    for (min, max, material) in FILLS {
        let region = WorldBounds::new(position(min), position(max))
            .expect("the room's fills have ordered corners");
        terrain.fill(region, material).expect("the room's fills have volume");
    }
    Room {
        terrain,
        grid: ColumnGrid {
            min_x: coordinate(0.0),
            min_y: coordinate(0.0),
            spacing: distance(1.0),
            columns: 10,
            rows: 8,
        },
        shading: Shading {
            lowest: coordinate(0.0),
            highest: coordinate(2.0),
        },
    }
}

fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).expect("the room's coordinates are in the world")
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("the room's distances are valid")
}

fn position([x, y, z]: [f64; 3]) -> WorldPosition {
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

#[cfg(test)]
#[path = "room.tests.rs"]
mod tests;
