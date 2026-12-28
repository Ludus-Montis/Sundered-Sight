//! What the player's held keys tell the character (spec 0004).

use api::Command;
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

#[cfg(test)]
#[path = "keys.tests.rs"]
mod tests;
