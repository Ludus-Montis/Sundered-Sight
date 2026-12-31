use std::{error::Error, fmt};

use api::FrontendError;

use crate::ContentError;
use game_sim::world::{SpawnError, WorldError};

/// Why the game couldn't be played to its end (Decision 0112-2).
#[derive(Debug)]
pub enum GameError {
    /// The game's content couldn't be loaded.
    Content(ContentError),
    /// The launch named a space the dungeon doesn't have (spec 0184, 4.1 point 5).
    UnknownStart(String),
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
            Self::Content(error) => write!(f, "the game's content couldn't be loaded: {error}"),
            Self::UnknownStart(name) => write!(f, "the dungeon has no space called {name:?}"),
            Self::Spawn(error) => write!(f, "the character couldn't be placed: {error}"),
            Self::Session(error) => write!(f, "the session couldn't be made: {error}"),
            Self::Frontend(error) => write!(f, "{error}"),
        }
    }
}

impl Error for GameError {
    /// The content's or the frontend's error, when one of them failed.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Content(error) => Some(error),
            Self::Frontend(error) => Some(error),
            Self::UnknownStart(_) | Self::Spawn(_) | Self::Session(_) => None,
        }
    }
}
