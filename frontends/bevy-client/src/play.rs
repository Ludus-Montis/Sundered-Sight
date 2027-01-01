//! The session the client drives: the player's keys and real time in.

use api::{Command, Session};
use bevy::prelude::*;

use crate::{
    camera::OrbitCamera,
    keys::{command_from, presses_from, running_from},
};

/// The player's session, which the keys and real time drive (Decision 0095-3).
#[derive(Resource)]
pub(crate) struct Game(pub(crate) Box<dyn Session>);

// Every frame: the keys pressed or released this frame give their commands (a jump, a
// development push or toggle), the character looks where the camera faces (spec 0184, 4.1
// point 9) and runs while Shift is held (point 14), the held keys tell it where to walk, the
// way the camera faces, then the frame's time passes. The command comes first, so the ticks this frame runs
// act on this frame's keys. Virtual time is real time while playing, and one fixed timestep
// a frame while capturing.
pub(crate) fn play(
    keys: Res<ButtonInput<KeyCode>>,
    camera: Res<OrbitCamera>,
    time: Res<Time>,
    mut game: ResMut<Game>,
) {
    for command in presses_from(&keys) {
        game.0.command(command);
    }
    game.0.command(Command::Face(camera.facing()));
    game.0.command(Command::Run(running_from(&keys)));
    game.0.command(command_from(&keys, camera.facing()));
    game.0.advance(time.delta());
}
