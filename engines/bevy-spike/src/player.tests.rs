use super::*;

const DIAGONAL: f64 = std::f64::consts::FRAC_1_SQRT_2;

fn held(keys: &[KeyCode]) -> ButtonInput<KeyCode> {
    let mut input = ButtonInput::default();
    for &key in keys {
        input.press(key);
    }
    input
}

/// The horizontal parts of the direction the keys move in, or `None` for standing.
fn heading(keys: &[KeyCode]) -> Option<(f64, f64)> {
    match intent_from(&held(keys)) {
        Intent::Stand => None,
        Intent::Move(direction) => Some((direction.x(), direction.y())),
    }
}

#[test]
fn no_keys_stand() {
    assert_eq!(heading(&[]), None);
}

#[test]
fn each_key_moves_its_way() {
    assert_eq!(heading(&[KeyCode::KeyW]), Some((0.0, 1.0)));
    assert_eq!(heading(&[KeyCode::KeyS]), Some((0.0, -1.0)));
    assert_eq!(heading(&[KeyCode::KeyD]), Some((1.0, 0.0)));
    assert_eq!(heading(&[KeyCode::KeyA]), Some((-1.0, 0.0)));
}

#[test]
fn the_arrows_match_wasd() {
    assert_eq!(heading(&[KeyCode::ArrowUp]), heading(&[KeyCode::KeyW]));
    assert_eq!(heading(&[KeyCode::ArrowDown]), heading(&[KeyCode::KeyS]));
    assert_eq!(heading(&[KeyCode::ArrowRight]), heading(&[KeyCode::KeyD]));
    assert_eq!(heading(&[KeyCode::ArrowLeft]), heading(&[KeyCode::KeyA]));
}

#[test]
fn two_keys_move_diagonally() {
    let (x, y) = heading(&[KeyCode::KeyW, KeyCode::KeyD]).unwrap();
    assert!((x - DIAGONAL).abs() < 1e-12 && (y - DIAGONAL).abs() < 1e-12);
}

#[test]
fn opposite_keys_cancel() {
    assert_eq!(heading(&[KeyCode::KeyA, KeyCode::KeyD]), None);
    assert_eq!(heading(&[KeyCode::KeyW, KeyCode::ArrowDown]), None);
}

#[test]
fn the_body_spawns_on_the_room_floor() {
    let mut world = game_sim::world::World::new(crate::terrain_view::dungeon_room().terrain);
    assert!(world.spawn_character(spawn_point(), physique()).is_ok());
}
