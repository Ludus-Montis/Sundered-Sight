use super::*;

fn make_map(rows: &[&str]) -> Map {
    Map::from_rows(rows)
}

#[test]
fn can_move_onto_grass() {
    let map = make_map(&["..."]);

    let current = WorldPosition {
        x: 0,
        y: 0,
        elevation: 0,
    };

    let result = try_move(&map, current, Direction::East);

    assert_eq!(
        result,
        Ok(WorldPosition {
            x: 1,
            y: 0,
            elevation: 0,
        })
    );
}

#[test]
fn cannot_move_outside_map() {
    let map = make_map(&["."]);

    let current = WorldPosition {
        x: 0,
        y: 0,
        elevation: 0,
    };

    let result = try_move(&map, current, Direction::West);

    assert_eq!(result, Err(MoveError::OutsideMap));
}

#[test]
fn cannot_move_into_tree() {
    let map = make_map(&[".T"]);

    let current = WorldPosition {
        x: 0,
        y: 0,
        elevation: 0,
    };

    let result = try_move(&map, current, Direction::East);

    assert_eq!(result, Err(MoveError::ImpassableTerrain));
}

#[test]
fn cannot_move_into_water() {
    let map = make_map(&[".~"]);

    let current = WorldPosition {
        x: 0,
        y: 0,
        elevation: 0,
    };

    let result = try_move(&map, current, Direction::East);

    assert_eq!(result, Err(MoveError::ImpassableTerrain));
}

#[test]
fn cannot_climb_two_elevation_levels() {
    let map = make_map(&[".^"]);

    let current = WorldPosition {
        x: 0,
        y: 0,
        elevation: 0,
    };

    let result = try_move(&map, current, Direction::East);

    assert_eq!(result, Err(MoveError::TooSteep));
}
