//! Sundered-Sight: the game, run on the frontend the command line names (Decision 0112-2,
//! spec 0006 3a.5). The one place that names a frontend.

use std::{error::Error, process::ExitCode};

use api::Frontend;
use bevy_client::BevyClient;
use sundered_sight::{FrontendName, Launch};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Reads the command line, builds the frontend it names and plays the game on it, from the
/// content folder it names, or the one beside the executable, or `content/`, with the character
/// in the space it names or the content's own start.
fn run() -> Result<(), Box<dyn Error>> {
    let launch = Launch::from_args(std::env::args())?;
    let frontend: Box<dyn Frontend> = match launch.frontend {
        FrontendName::Bevy => Box::new(BevyClient::from_args(launch.args)),
    };
    let content = game::content_dir(launch.content, std::env::current_exe().ok());
    game::play_starting(frontend, &content, launch.start.as_deref())?;
    Ok(())
}
