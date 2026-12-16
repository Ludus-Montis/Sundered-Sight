use super::*;

#[test]
fn from_two_rows_of_three_characters_has_expected_dimensions() {
    let map = Map::from_rows(&["...", "^^#"]);

    assert_eq!(map.width, 3);
    assert_eq!(map.height, 2);
    assert_eq!(map.cells.len(), 6);
}

fn assert_character_maps_to(symbol: char, terrain: TerrainType, ground_z: i16) {
    let row = symbol.to_string();
    let map = Map::from_rows(&[row.as_str()]);

    assert_eq!(map.cell_at(0, 0), Some(&Cell { terrain, ground_z }));
}

#[test]
fn dot_produces_grass_at_ground_level() {
    assert_character_maps_to('.', TerrainType::Grass, 0);
}

#[test]
fn t_produces_tree_at_ground_level() {
    assert_character_maps_to('T', TerrainType::Tree, 0);
}

#[test]
fn tilde_produces_water_at_ground_level() {
    assert_character_maps_to('~', TerrainType::Water, 0);
}

#[test]
fn r_produces_rock_at_ground_level() {
    assert_character_maps_to('R', TerrainType::Rock, 0);
}

#[test]
fn caret_produces_raised_rock() {
    assert_character_maps_to('^', TerrainType::Rock, 2);
}

#[test]
fn hash_produces_boundary_at_ground_level() {
    assert_character_maps_to('#', TerrainType::Boundary, 0);
}

#[test]
fn cell_at_returns_correct_cell_for_valid_coordinates() {
    let map = Map::from_rows(&[".T", "~R"]);

    assert_eq!(
        map.cell_at(0, 0),
        Some(&Cell {
            terrain: TerrainType::Grass,
            ground_z: 0,
        })
    );
    assert_eq!(
        map.cell_at(1, 0),
        Some(&Cell {
            terrain: TerrainType::Tree,
            ground_z: 0,
        })
    );
    assert_eq!(
        map.cell_at(0, 1),
        Some(&Cell {
            terrain: TerrainType::Water,
            ground_z: 0,
        })
    );
    assert_eq!(
        map.cell_at(1, 1),
        Some(&Cell {
            terrain: TerrainType::Rock,
            ground_z: 0,
        })
    );
}

#[test]
fn cell_at_returns_none_outside_map() {
    let map = Map::from_rows(&["..", ".."]);

    assert_eq!(map.cell_at(-1, 0), None);
    assert_eq!(map.cell_at(0, -1), None);
    assert_eq!(map.cell_at(-1, -1), None);
    assert_eq!(map.cell_at(2, 0), None);
    assert_eq!(map.cell_at(0, 2), None);
    assert_eq!(map.cell_at(i32::MAX, i32::MAX), None);
}

#[test]
fn forest_clearing_is_non_empty_and_internally_consistent() {
    let map = Map::forest_clearing();

    assert!(map.width > 0);
    assert!(map.height > 0);
    assert_eq!(map.cells.len(), map.width * map.height);

    for y in 0..map.height {
        for x in 0..map.width {
            let index = y * map.width + x;
            assert_eq!(map.cell_at(x as i32, y as i32), Some(&map.cells[index]));
        }
    }
}
