//! What the player's held keys tell the character (spec 0004).

use api::{Command, Develop, Side};
use bevy::input::{ButtonInput, keyboard::KeyCode};
use quantities::spatial::Direction;

/// What the held keys tell the character, walking the way the camera faces: W or the up
/// arrow walks toward `facing`, S away, D and A to its right and left; two together walk
/// diagonally, and none (or opposite keys cancelling) stops (spec 0006, 3a.6 D1).
pub fn command_from(keys: &ButtonInput<KeyCode>, facing: Direction) -> Command {
    let axis = |positive: [KeyCode; 2], negative: [KeyCode; 2]| {
        f64::from(u8::from(keys.any_pressed(positive)))
            - f64::from(u8::from(keys.any_pressed(negative)))
    };
    let right = axis(
        [KeyCode::KeyD, KeyCode::ArrowRight],
        [KeyCode::KeyA, KeyCode::ArrowLeft],
    );
    let forward = axis(
        [KeyCode::KeyW, KeyCode::ArrowUp],
        [KeyCode::KeyS, KeyCode::ArrowDown],
    );
    // Forward is `facing`; right is a quarter turn clockwise from it, seen from above.
    let (fx, fy) = (facing.x(), facing.y());
    let east = forward * fx + right * fy;
    let north = forward * fy - right * fx;
    Direction::from_components(east, north, 0.0).map_or(Command::Stop, Command::Move)
}

/// Whether the held keys run: either Shift (spec 0184, 4.1 point 14).
pub fn running_from(keys: &ButtonInput<KeyCode>) -> bool {
    keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
}

/// The commands the keys that changed this frame give, each once: Space down begins a jump and
/// Space up launches it (spec 0184, 4.1 point 2); I, J, K and M push the character from its
/// front, left, right and behind, F5, F6 and F7 change its trial (4.1 point 3), and R puts it
/// back where it began (point 12). Keys that
/// went down together come in no set order. Costs nothing per frame beyond the keys that
/// changed; allocates nothing.
pub fn presses_from(keys: &ButtonInput<KeyCode>) -> impl Iterator<Item = Command> + '_ {
    let pressed = keys.get_just_pressed().copied().filter_map(pressed);
    let released = keys.just_released(KeyCode::Space).then_some(Command::Jump);
    pressed.chain(released)
}

/// What pressing `key` gives, if anything but walking.
fn pressed(key: KeyCode) -> Option<Command> {
    // THROWAWAY until 4.3's hits and the owner's choice of jump (spec 0184, 4.1 points 3 and
    // 4): every key here but Space.
    let develop = match key {
        KeyCode::Space => return Some(Command::BeginJump),
        KeyCode::KeyI => Develop::Push(Side::Front),
        KeyCode::KeyJ => Develop::Push(Side::Left),
        KeyCode::KeyK => Develop::Push(Side::Right),
        KeyCode::KeyM => Develop::Push(Side::Behind),
        KeyCode::F5 => Develop::CycleJumpStyle,
        KeyCode::F6 => Develop::ToggleAirSteering,
        KeyCode::F7 => Develop::ToggleWeighted,
        KeyCode::KeyR => Develop::Reset,
        _ => return None,
    };
    Some(Command::Develop(develop))
}

#[cfg(test)]
#[path = "keys.tests.rs"]
mod tests;
