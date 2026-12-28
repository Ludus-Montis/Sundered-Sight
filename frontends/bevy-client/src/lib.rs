//! The Bevy client (Decisions 0047, 0112-2): it draws what an `api::Session` sends, and turns
//! the player's keys into commands. It never sees the world: it depends only on `api`,
//! `view`, `form` and `quantities`.

pub mod capture;
mod draw;
pub mod keys;
mod play;
// THROWAWAY until 3a.5: public only while the spike draws with them; private once it goes.
pub mod screen;
pub mod tiles;

use api::{Frontend, FrontendError, Session};
use bevy::prelude::*;
use quantities::time::TICKS_PER_SECOND;

use capture::CapturePlugin;

/// The Bevy client, ready to run a session.
pub struct BevyClient {
    capture: CapturePlugin,
}

impl BevyClient {
    /// The client for these command-line arguments: its capture flags, without the program
    /// name (spec 0005, 0007).
    pub fn from_args(args: impl IntoIterator<Item = String>) -> Self {
        Self {
            capture: CapturePlugin::from_args(args),
        }
    }
}

impl Frontend for BevyClient {
    /// Opens the window and plays `session` until the player quits, or a capture is done.
    fn run(self: Box<Self>, session: Box<dyn Session>) -> Result<(), FrontendError> {
        let exit = App::new()
            .add_plugins(DefaultPlugins)
            .add_plugins(self.capture)
            // The session makes the ticks; captures still step virtual time by this timestep,
            // one a frame (Decision 0079-1).
            .insert_resource(Time::<Fixed>::from_hz(TICKS_PER_SECOND as f64))
            .insert_resource(play::Game(session))
            .add_plugins(draw::DrawPlugin)
            .add_systems(Update, (play::play, draw::draw).chain())
            .run();
        match exit {
            AppExit::Success => Ok(()),
            AppExit::Error(code) => Err(FrontendError::new(format!(
                "the Bevy app exited with code {code}"
            ))),
        }
    }
}
