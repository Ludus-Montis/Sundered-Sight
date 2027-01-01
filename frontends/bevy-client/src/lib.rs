//! The Bevy client (Decisions 0047, 0112-2): it draws what an `api::Session` sends, and turns
//! the player's keys into commands. It never sees the world: it depends only on `api`,
//! `view`, `form`, `surface` and `quantities`.

mod axes;
mod camera;
pub mod capture;
mod colour_name;
mod cue;
mod development_line;
mod draw;
mod face_colours;
mod figure;
pub mod keys;
mod known;
mod looks;
mod pattern;
mod play;
mod probe;
mod surface_pattern;
mod terrain_mesh;
mod wording;

use api::{Frontend, FrontendError, Session};
use bevy::prelude::*;
use quantities::time::TICKS_PER_SECOND;

use capture::CapturePlugin;
pub use known::{Known, Pinged, reading};
pub use looks::Looks;
pub use pattern::{LookValues, Values};
pub use surface_pattern::{
    PatternTuning, SurfaceMaterial, SurfacePattern, SurfacePatternPlugin, surface_material,
};
pub use terrain_mesh::terrain_mesh;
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
                SurfacePatternPlugin,
                draw::DrawPlugin,
                cue::CuePlugin,
                probe::ProbePlugin,
                development_line::DevelopmentLinePlugin,
            ))
            .add_systems(
                Update,
                (
                    camera::steer,
                    play::play,
                    draw::draw,
                    // After `draw`, once what it spawned exists: a figure first drawn this frame
                    // is placed by the pose that came with it (spec 0184, 4.2).
                    draw::pose_figures,
                    // In the same frame as `draw`, after it (the tuple is chained), so a look
                    // drawn for the first time has its values before it is rendered.
                    draw::upload_looks,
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
