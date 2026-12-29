//! The game: builds the world's session from its content (the room, the character, what
//! things are made of), and runs a frontend on it (Decision 0112-2). Headless: it runs any
//! frontend through `api::Frontend`, and names none. The binary that picks one is
//! `sundered-sight`.

mod content;
mod content_dir;
mod content_error;
mod file_error;
mod game_error;
mod labelled;
mod materials_file;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "wired into loading by part 3 of the pack loader, which removes this"
    )
)]
mod naming;
#[expect(
    dead_code,
    reason = "wired into loading by part 3 of the pack loader, which removes this"
)]
mod pack;
mod room_file;

use std::path::Path;

pub use content::{Content, ContentParts};
pub use content_dir::content_dir;
pub use content_error::ContentError;
pub use game_error::GameError;

use api::{Frontend, Session};
use host::PlaySession;

/// Plays the game from the content in `content`: builds the room, places the character, and
/// runs `frontend` on its session until the player quits.
///
/// # Errors
/// - [`GameError::Content`] if the content can't be loaded; no frontend is run.
/// - [`GameError::Spawn`] if the character can't be placed in the room.
/// - [`GameError::Session`] if its session can't be made.
/// - [`GameError::Frontend`] if the frontend stops on a failure.
pub fn play(frontend: Box<dyn Frontend>, content: &Path) -> Result<(), GameError> {
    frontend.run(session(content)?).map_err(GameError::Frontend)
}

/// The player's session, as `play` hands it to a frontend: the world of the content in
/// `content`, with the character standing at its spawn point.
///
/// # Errors
/// - [`GameError::Content`] if the content can't be loaded.
/// - [`GameError::Spawn`] if the character can't be placed in the room.
/// - [`GameError::Session`] if its session can't be made.
pub fn session(content: &Path) -> Result<Box<dyn Session>, GameError> {
    let ContentParts {
        mut world,
        spawn_point,
        physique,
    } = Content::load(content)
        .map_err(GameError::Content)?
        .into_parts();
    let character = world
        .spawn_creature(spawn_point, physique)
        .map_err(GameError::Spawn)?;
    let session = PlaySession::new(world, character).map_err(GameError::Session)?;
    Ok(Box::new(session))
}
