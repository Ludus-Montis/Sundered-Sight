use super::*;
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

#[test]
fn a_tile_centre_is_drawn_on_its_tile() {
    // Ten tiles across and eight up, centred on screen: tile (0, 0) is 4.5 tiles left of the
    // middle and 3.5 down; tile (7, 2) is 2.5 right and 1.5 down.
    let grid = grid();
    assert_eq!(
        world_to_screen(&grid, at(0.5, 0.5)),
        Vec2::new(-4.5 * TILE_SIZE, -3.5 * TILE_SIZE)
    );
    assert_eq!(
        world_to_screen(&grid, at(7.5, 2.5)),
        Vec2::new(2.5 * TILE_SIZE, -1.5 * TILE_SIZE)
    );
}

#[test]
fn a_point_between_centres_is_drawn_between_their_tiles() {
    let grid = grid();
    let between = world_to_screen(&grid, at(1.0, 0.5));
    let left = world_to_screen(&grid, at(0.5, 0.5));
    let right = world_to_screen(&grid, at(1.5, 0.5));
    assert_eq!(between, (left + right) / 2.0);
}

#[test]
fn north_is_up_the_screen() {
    let grid = grid();
    assert!(world_to_screen(&grid, at(0.5, 1.5)).y > world_to_screen(&grid, at(0.5, 0.5)).y);
}

#[test]
fn only_a_tile_centre_inside_the_grid_is_a_tile_centre() {
    let grid = grid();
    assert!(grid.is_tile_centre(at(0.5, 0.5)), "the corner tile");
    assert!(grid.is_tile_centre(at(9.5, 7.5)), "the far tile");
    assert!(!grid.is_tile_centre(at(0.75, 0.5)), "between centres");
    assert!(!grid.is_tile_centre(at(10.5, 0.5)), "past the last column");
    assert!(!grid.is_tile_centre(at(-0.5, 0.5)), "before the first");
    assert!(!grid.is_tile_centre(at(0.5, 8.5)), "past the last row");
}
