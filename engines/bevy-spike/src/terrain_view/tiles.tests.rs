//! Spec 0003 R1: each column of a grid becomes at most one tile, from its highest surface.
//!
//! Terrain spacing is 0.25 m and fill edges sit on whole metres, so every column centre
//! checked is at least 0.5 m from a fill's side, clear of the rounding at its edges.
use super::*;
use game_sim::terrain::{Material, Surface, Terrain};
use quantities::spatial::{WorldBounds, WorldCoordinate, WorldDistance, WorldPosition};

fn metres(value: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(value).expect("test value is a valid coordinate")
}

fn region(min: (f64, f64, f64), max: (f64, f64, f64)) -> WorldBounds {
    let corner = |(x, y, z): (f64, f64, f64)| WorldPosition::new(metres(x), metres(y), metres(z));
    WorldBounds::new(corner(min), corner(max)).expect("test bounds are ordered")
}

fn terrain() -> Terrain {
    let spacing = WorldDistance::from_metres(0.25).expect("test spacing is a distance");
    Terrain::new(spacing).expect("test spacing is above zero")
}

/// Three columns by two rows of 1 m each, from the origin.
fn grid() -> ColumnGrid {
    ColumnGrid {
        min_x: metres(0.0),
        min_y: metres(0.0),
        spacing: WorldDistance::from_metres(1.0).expect("test spacing is a distance"),
        columns: 3,
        rows: 2,
    }
}

fn tile(column: u32, row: u32, elevation: f64, material: Material) -> Tile {
    Tile {
        column,
        row,
        top: Surface {
            elevation: metres(elevation),
            material,
        },
    }
}

#[test]
fn empty_terrain_gives_no_tiles() {
    assert_eq!(top_tiles(&terrain(), &grid()), Vec::new());
}

#[test]
fn flat_ground_gives_a_tile_for_every_column() {
    let mut terrain = terrain();
    terrain.fill(region((-2.0, -2.0, -1.0), (5.0, 4.0, 0.5)), Material::Rock).expect("test fills have volume");

    let expected: Vec<Tile> = [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)]
        .into_iter()
        .map(|(column, row)| tile(column, row, 0.5, Material::Rock))
        .collect();
    assert_eq!(top_tiles(&terrain, &grid()), expected);
}

#[test]
fn columns_without_a_surface_give_no_tile() {
    let mut terrain = terrain();
    // Covers only the column at x 2..3, y 1..2.
    terrain.fill(region((2.0, 1.0, -1.0), (3.0, 2.0, 0.0)), Material::Soil).expect("test fills have volume");

    assert_eq!(
        top_tiles(&terrain, &grid()),
        vec![tile(2, 1, 0.0, Material::Soil)]
    );
}

#[test]
fn a_tile_shows_the_highest_surface() {
    let mut terrain = terrain();
    terrain.fill(region((-2.0, -2.0, -1.0), (5.0, 4.0, 0.0)), Material::Soil).expect("test fills have volume");
    // A slab over the column at x 1..2, y 0..1, with open air beneath it.
    terrain.fill(region((1.0, 0.0, 2.0), (2.0, 1.0, 2.5)), Material::Rock).expect("test fills have volume");

    let tiles = top_tiles(&terrain, &grid());

    assert!(tiles.contains(&tile(1, 0, 2.5, Material::Rock)));
    assert!(tiles.contains(&tile(0, 0, 0.0, Material::Soil)));
    assert_eq!(tiles.len(), 6);
}

#[test]
fn columns_are_sampled_at_their_centres() {
    let mut terrain = terrain();
    // 1 m square around (10, -4): the centre of the first of two 2 m columns whose grid
    // starts at (9, -5). Neither column's corners nor the second column's centre is in it.
    terrain.fill(region((9.5, -4.5, -1.0), (10.5, -3.5, 1.0)), Material::Rock).expect("test fills have volume");
    let grid = ColumnGrid {
        min_x: metres(9.0),
        min_y: metres(-5.0),
        spacing: WorldDistance::from_metres(2.0).expect("test spacing is a distance"),
        columns: 2,
        rows: 1,
    };

    assert_eq!(
        top_tiles(&terrain, &grid),
        vec![tile(0, 0, 1.0, Material::Rock)]
    );
}
