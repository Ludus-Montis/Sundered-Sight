use std::{error::Error, fmt};

use api::FrontendError;
use game_sim::world::{SpawnError, WorldError};

/// Why the game couldn't be played to its end (Decision 0112-2).
#[derive(Debug)]
pub enum GameError {
    /// The character couldn't be placed in the room.
    Spawn(SpawnError),
    /// The character's session couldn't be made.
    Session(WorldError),
    /// The frontend stopped on a failure.
    Frontend(FrontendError),
}

impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spawn(error) => write!(f, "the character couldn't be placed: {error:?}"),
            Self::Session(error) => write!(f, "the session couldn't be made: {error:?}"),
            Self::Frontend(error) => write!(f, "{error}"),
        }
    }
}

impl Error for GameError {
    /// The frontend's error, when it is the frontend that failed.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Frontend(error) => Some(error),
            Self::Spawn(_) | Self::Session(_) => None,
        }
    }
}
