use super::*;
use game_sim::terrain::{Material, Surface};
use quantities::spatial::WorldDistance;

fn grid() -> ColumnGrid {
    ColumnGrid {
        min_x: coordinate(0.0),
        min_y: coordinate(0.0),
        spacing: WorldDistance::from_metres(1.0).unwrap(),
        columns: 10,
        rows: 8,
    }
}

fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).unwrap()
}

fn at(x: f64, y: f64) -> WorldPosition {
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(0.0))
}

fn tile(column: u32, row: u32) -> Tile {
    Tile {
        column,
        row,
        top: Surface {
            elevation: coordinate(0.0),
            material: Material::Soil,
        },
    }
}

#[test]
fn a_column_centre_is_drawn_on_its_tile() {
    let grid = grid();
    assert_eq!(
        world_to_screen(&grid, at(0.5, 0.5)),
        tile_to_screen(&grid, &tile(0, 0))
    );
    assert_eq!(
        world_to_screen(&grid, at(7.5, 2.5)),
        tile_to_screen(&grid, &tile(7, 2))
    );
}

#[test]
fn a_point_between_centres_is_drawn_between_their_tiles() {
    let grid = grid();
    let between = world_to_screen(&grid, at(1.0, 0.5));
    let left = tile_to_screen(&grid, &tile(0, 0));
    let right = tile_to_screen(&grid, &tile(1, 0));
    assert_eq!(between, (left + right) / 2.0);
}

#[test]
fn north_is_up_the_screen() {
    let grid = grid();
    assert!(world_to_screen(&grid, at(0.5, 1.5)).y > world_to_screen(&grid, at(0.5, 0.5)).y);
}
