//! What the player's held keys tell the character (spec 0004).

use api::Command;
use bevy::input::{ButtonInput, keyboard::KeyCode};
use quantities::spatial::Direction;

/// What the held keys tell the character: WASD or the arrows move that way, two together
/// move diagonally, and none (or opposite keys cancelling) stops. North is +Y.
pub fn command_from(keys: &ButtonInput<KeyCode>) -> Command {
    let axis = |positive: [KeyCode; 2], negative: [KeyCode; 2]| {
        f64::from(u8::from(keys.any_pressed(positive)))
            - f64::from(u8::from(keys.any_pressed(negative)))
    };
    let east = axis(
        [KeyCode::KeyD, KeyCode::ArrowRight],
        [KeyCode::KeyA, KeyCode::ArrowLeft],
    );
    let north = axis(
        [KeyCode::KeyW, KeyCode::ArrowUp],
        [KeyCode::KeyS, KeyCode::ArrowDown],
    );
    Direction::from_components(east, north, 0.0).map_or(Command::Stop, Command::Move)
}

#[cfg(test)]
#[path = "keys.tests.rs"]
mod tests;
