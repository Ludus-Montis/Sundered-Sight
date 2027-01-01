use super::*;

// Spec 0184, 4.1 R13: the keys held, as the development line names them.
#[test]
fn held_keys_are_named_plainly_in_order() {
    let mut keys = ButtonInput::<KeyCode>::default();
    for key in [
        KeyCode::Space,
        KeyCode::KeyW,
        KeyCode::ArrowUp,
        KeyCode::F5,
        KeyCode::KeyD,
    ] {
        keys.press(key);
    }

    assert_eq!(held(&keys), "Keys: D F5 Space Up W");
    assert_eq!(held(&ButtonInput::default()), "Keys: none");
}
