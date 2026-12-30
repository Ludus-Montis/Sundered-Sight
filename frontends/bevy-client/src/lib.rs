//! The Bevy client (Decisions 0047, 0112-2): it draws what an `api::Session` sends, and turns
//! the player's keys into commands. It never sees the world: it depends only on `api`,
//! `view`, `form`, `surface` and `quantities`.

mod axes;
mod camera;
pub mod capture;
mod cue;
mod draw;
mod face_colours;
pub mod keys;
mod known;
mod looks;
mod pattern;
mod play;
mod probe;
mod terrain_mesh;
mod terrain_pattern;
mod wording;

use api::{Frontend, FrontendError, Session};
use bevy::prelude::*;
use quantities::time::TICKS_PER_SECOND;

use capture::CapturePlugin;
pub use known::{Known, Pinged, Touched, reading};
pub use looks::Looks;
pub use pattern::{Pattern, pattern};
pub use terrain_mesh::terrain_mesh;
pub use terrain_pattern::{
    TerrainMaterial, TerrainPattern, TerrainPatternPlugin, terrain_material,
};
pub use wording::worded;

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
            .init_resource::<camera::OrbitCamera>()
            .init_resource::<Known>()
            .add_plugins((
                TerrainPatternPlugin,
                draw::DrawPlugin,
                cue::CuePlugin,
                probe::ProbePlugin,
            ))
            .add_systems(
                Update,
                (
                    camera::steer,
                    play::play,
                    draw::draw,
                    camera::follow,
                    cue::fade,
                    probe::probe,
                )
                    .chain(),
            )
            .run();
        match exit {
            AppExit::Success => Ok(()),
            AppExit::Error(code) => Err(FrontendError::new(format!(
                "the Bevy app exited with code {code}"
            ))),
        }
    }
}
