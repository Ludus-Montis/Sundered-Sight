//! The character the keys steer: where it starts, its body, and what the keys ask of it.
//!
//! THROWAWAY until 3a: the spawn point and body move to `game`, which builds the session,
//! and the keys map to an `api` command rather than a simulation `Intent` (Decision 0020-1).
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use game_sim::intent::Intent;
use game_sim::world::Physique;
use quantities::motion::Speed;
use quantities::spatial::{Direction, WorldCoordinate, WorldDistance, WorldPosition};

/// Where the character is spawned: on the room's open floor, west of the steps.
pub fn spawn_point() -> WorldPosition {
    let coordinate =
        |metres| WorldCoordinate::from_metres(metres).expect("the spawn point is in the world");
    WorldPosition::new(coordinate(2.5), coordinate(2.5), coordinate(0.0))
}

/// A person-sized body: 1.8 m tall, walking 1.5 m/s (0.05 m a tick), able to climb the
/// room's 0.5 m steps with some margin.
pub fn physique() -> Physique {
    let distance = |metres| WorldDistance::from_metres(metres).expect("the body's sizes are valid");
    Physique {
        height: distance(1.8),
        step_height: distance(0.6),
        walking_speed: Speed::from_metres_per_second(1.5).expect("the walking speed is valid"),
    }
}

/// What the held keys ask for: WASD or the arrows move that way, two together move
/// diagonally, and none (or opposite keys cancelling) stands still. North is +Y.
pub fn intent_from(keys: &ButtonInput<KeyCode>) -> Intent {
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
    Direction::from_components(east, north, 0.0).map_or(Intent::Stand, Intent::Move)
}

#[cfg(test)]
#[path = "player.tests.rs"]
mod tests;
