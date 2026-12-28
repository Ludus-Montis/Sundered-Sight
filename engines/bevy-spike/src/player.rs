//! The character the keys steer: where it starts, and its body.
//!
//! THROWAWAY until 3a.5: `game` has the spawn point and body, and builds the session
//! (Decision 0020-1, spec 0006).
use game_sim::world::Physique;
use quantities::{
    motion::Speed,
    spatial::{WorldCoordinate, WorldDistance, WorldPosition},
};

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

#[cfg(test)]
#[path = "player.tests.rs"]
mod tests;
