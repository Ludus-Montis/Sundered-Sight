// THROWAWAY until 3b.1: content as data (#109) gives the character its body and its place.
//! The player's character: where it starts in the room, and its body.

use game_sim::world::Physique;
use quantities::spatial::WorldPosition;
use quantities::{motion::Speed, spatial::WorldDistance};

use super::room;

/// Where the character starts: on the room's open floor, west of the steps.
///
/// Throwaway until 3b.1: public only so the walk test builds the same world; content as
/// data (#109) replaces it.
pub fn spawn_point() -> WorldPosition {
    room::position([2.5, 2.5, 0.0])
}

/// A person-sized body: 1.8 m tall, walking 1.5 m/s (0.05 m a tick), able to climb the room's
/// 0.5 m steps with some margin.
///
/// Throwaway until 3b.1: public only so the walk test builds the same world; content as
/// data (#109) replaces it.
///
/// # Panics
/// Never: its sizes and speed are fixed and valid, so a panic is a bug in this file.
#[expect(
    clippy::expect_used,
    reason = "the body's sizes are fixed and valid, so a failure is a bug in this file"
)]
pub fn physique() -> Physique {
    let distance = |metres| WorldDistance::from_metres(metres).expect("a valid size");
    Physique {
        height: distance(1.8),
        step_height: distance(0.6),
        walking_speed: Speed::from_metres_per_second(1.5).expect("a valid speed"),
    }
}
