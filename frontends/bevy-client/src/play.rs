//! The session the client drives: the player's keys and real time in.

use api::Session;
use bevy::prelude::*;

use crate::{camera::OrbitCamera, keys::command_from};

/// The player's session, which the keys and real time drive (Decision 0095-3).
#[derive(Resource)]
pub(crate) struct Game(pub(crate) Box<dyn Session>);

// Every frame: the held keys tell the character what to do, walking the way the camera
// faces, then the frame's time passes. The command comes first, so the ticks this frame runs
// act on this frame's keys. Virtual time is real time while playing, and one fixed timestep
// a frame while capturing.
pub(crate) fn play(
    keys: Res<ButtonInput<KeyCode>>,
    camera: Res<OrbitCamera>,
    time: Res<Time>,
    mut game: ResMut<Game>,
) {
    game.0.command(command_from(&keys, camera.facing()));
    game.0.advance(time.delta());
}
