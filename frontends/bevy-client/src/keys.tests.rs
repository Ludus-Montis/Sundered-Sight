use super::*;

const DIAGONAL: f64 = std::f64::consts::FRAC_1_SQRT_2;

fn held(keys: &[KeyCode]) -> ButtonInput<KeyCode> {
    let mut input = ButtonInput::default();
    for &key in keys {
        input.press(key);
    }
    input
}

fn facing(x: f64, y: f64) -> Direction {
    Direction::from_components(x, y, 0.0).expect("a direction")
}

/// The horizontal parts of the direction the keys move in, facing north, or `None` for
/// stopping.
fn heading(keys: &[KeyCode]) -> Option<(f64, f64)> {
    heading_facing(keys, facing(0.0, 1.0))
}

/// The same, facing `towards`.
fn heading_facing(keys: &[KeyCode], towards: Direction) -> Option<(f64, f64)> {
    match command_from(&held(keys), towards) {
        Command::Stop => None,
        Command::Move(direction) => Some((direction.x(), direction.y())),
        other => panic!("the walking keys give only moves and stops, not {other:?}"),
    }
}

#[test]
fn no_keys_stop() {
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
fn the_keys_turn_with_the_camera() {
    let east = facing(1.0, 0.0);
    let near = |found: Option<(f64, f64)>, (x, y): (f64, f64)| {
        found.is_some_and(|(fx, fy)| (fx - x).abs() < 1e-12 && (fy - y).abs() < 1e-12)
    };
    assert!(
        near(heading_facing(&[KeyCode::KeyW], east), (1.0, 0.0)),
        "W walks east"
    );
    assert!(
        near(heading_facing(&[KeyCode::KeyD], east), (0.0, -1.0)),
        "D walks south"
    );
    assert!(
        near(heading_facing(&[KeyCode::KeyS], east), (-1.0, 0.0)),
        "S walks west"
    );
}
