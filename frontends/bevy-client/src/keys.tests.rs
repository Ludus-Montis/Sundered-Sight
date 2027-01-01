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

/// The commands the keys' changes give this frame, after `pressed` went down and `released`
/// came up.
fn changed(pressed: &[KeyCode], released: &[KeyCode]) -> Vec<Command> {
    let mut input = ButtonInput::default();
    for &key in released {
        input.press(key);
    }
    input.clear();
    for &key in released {
        input.release(key);
    }
    for &key in pressed {
        input.press(key);
    }
    presses_from(&input).collect()
}

// Spec 0184, 4.1 R12.
#[test]
fn the_jump_and_development_keys_map_to_commands() {
    use api::{Develop, Side};
    let cases = [
        (KeyCode::KeyI, Command::Develop(Develop::Push(Side::Front))),
        (KeyCode::KeyJ, Command::Develop(Develop::Push(Side::Left))),
        (KeyCode::KeyK, Command::Develop(Develop::Push(Side::Right))),
        (KeyCode::KeyM, Command::Develop(Develop::Push(Side::Behind))),
        (KeyCode::F5, Command::Develop(Develop::CycleJumpStyle)),
        (KeyCode::F6, Command::Develop(Develop::ToggleAirSteering)),
        (KeyCode::F7, Command::Develop(Develop::ToggleWeighted)),
        (KeyCode::KeyR, Command::Develop(Develop::Reset)),
        (KeyCode::Space, Command::BeginJump),
    ];
    for (key, command) in cases {
        assert_eq!(changed(&[key], &[]), [command], "pressing {key:?}");
    }
    assert_eq!(changed(&[], &[KeyCode::Space]), [Command::Jump], "Space up");
    assert_eq!(changed(&[], &[]), [], "no change, no command");
    assert_eq!(
        changed(&[], &[KeyCode::KeyI, KeyCode::F5]),
        [],
        "releasing the others does nothing"
    );
}

#[test]
fn a_held_key_gives_its_command_once() {
    let mut input = ButtonInput::default();
    input.press(KeyCode::Space);
    input.press(KeyCode::KeyI);
    input.clear();
    assert_eq!(
        presses_from(&input).count(),
        0,
        "held since an earlier frame"
    );
}

// Spec 0184, 4.1 point 14: either Shift runs.
#[test]
fn either_shift_runs() {
    assert!(!running_from(&held(&[KeyCode::KeyW])));
    assert!(running_from(&held(&[KeyCode::KeyW, KeyCode::ShiftLeft])));
    assert!(running_from(&held(&[KeyCode::ShiftRight])));
}
