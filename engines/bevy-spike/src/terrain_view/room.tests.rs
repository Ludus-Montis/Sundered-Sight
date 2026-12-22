//! Spec 0003 R3: the room holds a floor, walls and steps, in soil and rock.
use super::*;
use crate::terrain_view::{Tile, top_tiles};
use game_sim::terrain::{Material, Surface};
use quantities::spatial::WorldCoordinate;

fn top_at(tiles: &[Tile], column: u32, row: u32) -> Option<Surface> {
    tiles
        .iter()
        .find(|tile| tile.column == column && tile.row == row)
        .map(|tile| tile.top)
}

fn surface(elevation: f64, material: Material) -> Option<Surface> {
    Some(Surface {
        elevation: WorldCoordinate::from_metres(elevation).expect("test value is a coordinate"),
        material,
    })
}

#[test]
fn every_column_of_the_room_has_a_tile() {
    let room = dungeon_room();

    let tiles = top_tiles(&room.terrain, &room.grid);

    let columns = usize::try_from(room.grid.columns * room.grid.rows).expect("a small room");
    assert_eq!(tiles.len(), columns);
}

#[test]
fn the_room_has_its_floor_walls_and_steps() {
    let room = dungeon_room();

    let tiles = top_tiles(&room.terrain, &room.grid);

    // Columns are 1 m; the room's corner is column 0, row 0.
    assert_eq!(top_at(&tiles, 3, 3), surface(0.0, Material::Soil), "floor");
    assert_eq!(
        top_at(&tiles, 0, 0),
        surface(2.0, Material::Rock),
        "corner wall"
    );
    assert_eq!(
        top_at(&tiles, 4, 7),
        surface(2.0, Material::Rock),
        "far wall"
    );
    assert_eq!(
        top_at(&tiles, 6, 3),
        surface(0.5, Material::Rock),
        "lower step"
    );
    assert_eq!(
        top_at(&tiles, 8, 1),
        surface(1.0, Material::Rock),
        "upper step"
    );
    assert_eq!(
        top_at(&tiles, 2, 5),
        surface(0.25, Material::Soil),
        "soil bed"
    );
}
