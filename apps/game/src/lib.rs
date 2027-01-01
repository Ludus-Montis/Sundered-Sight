//! The game: builds the world's session from its content (the room, the character, what
//! things are made of), and runs a frontend on it (Decision 0112-2). Headless: it runs any
//! frontend through `api::Frontend`, and names none. The binary that picks one is
//! `sundered-sight`.

mod backgrounds_file;
mod categories;
mod character_file;
mod content;
mod content_dir;
mod content_error;
mod content_file;
mod file_error;
mod game_error;
mod kinds_file;
mod knowing;
mod labelled;
mod materials_file;
mod naming;
mod pack;
mod room_file;
mod sense_names;

use std::path::Path;

pub use content::{Content, ContentParts};
pub use content_dir::{build_beside, content_dir};
pub use content_error::ContentError;
pub use game_error::GameError;

use api::{Frontend, Session};
use host::PlaySession;

/// Plays the game from the content in `content`, the character in its own start space:
/// `play_starting` with no space named.
///
/// # Errors
/// As [`play_starting`].
pub fn play(frontend: Box<dyn Frontend>, content: &Path) -> Result<(), GameError> {
    play_starting(frontend, content, None)
}

/// Plays the game from the content in `content`: builds the dungeon, places the character in
/// the space `start` names (or its own start space with none), and runs `frontend` on its
/// session until the player quits.
///
/// # Errors
/// - [`GameError::Content`] if the content can't be loaded; no frontend is run.
/// - [`GameError::UnknownStart`] if `start` names no space.
/// - [`GameError::Spawn`] if the character can't be placed in the dungeon.
/// - [`GameError::Session`] if its session can't be made.
/// - [`GameError::Frontend`] if the frontend stops on a failure.
pub fn play_starting(
    frontend: Box<dyn Frontend>,
    content: &Path,
    start: Option<&str>,
) -> Result<(), GameError> {
    frontend
        .run(session_starting(content, start)?)
        .map_err(GameError::Frontend)
}

/// The player's session, the character in its own start space: `session_starting` with no
/// space named.
///
/// # Errors
/// As [`session_starting`].
pub fn session(content: &Path) -> Result<Box<dyn Session>, GameError> {
    session_starting(content, None)
}

/// The player's session, as `play` hands it to a frontend: the world of the content in
/// `content`, with the character standing in the space `start` names, or its own start space
/// with none (spec 0184, 4.1 point 5), knowing what its background teaches.
///
/// # Errors
/// - [`GameError::Content`] if the content can't be loaded.
/// - [`GameError::UnknownStart`] if `start` names no space.
/// - [`GameError::Spawn`] if the character can't be placed in the dungeon.
/// - [`GameError::Session`] if its session can't be made.
pub fn session_starting(
    content: &Path,
    start: Option<&str>,
) -> Result<Box<dyn Session>, GameError> {
    let ContentParts {
        mut world,
        spaces,
        start: own,
        body,
        senses,
        knowledge,
        development,
        ..
    } = Content::load(content)
        .map_err(GameError::Content)?
        .into_parts();
    let name = start.unwrap_or(&own);
    let at = *spaces
        .get(name)
        .ok_or_else(|| GameError::UnknownStart(name.to_owned()))?;
    let character = world
        .spawn_creature(at, body, senses)
        .map_err(GameError::Spawn)?;
    let session = PlaySession::new(world, character, knowledge)
        .map_err(GameError::Session)?
        .developing_with(development);
    let session = match build_beside(content) {
        Some(build) => session.built(build),
        None => session,
    };
    Ok(Box::new(session))
}
