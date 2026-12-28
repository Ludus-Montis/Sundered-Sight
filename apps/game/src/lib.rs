//! The game: builds the room, the character and the world's session, and runs a frontend on
//! it (Decision 0112-2). Headless: it runs any frontend through `api::Frontend`, and names
//! none. The binary that picks one is `sundered-sight`.

mod character;
mod game_error;
mod room;

pub use character::{physique, spawn_point};
pub use game_error::GameError;
pub use room::dungeon_room;

use api::{Frontend, Session};
use game_sim::world::World;
use host::PlaySession;

/// Plays the game: builds the room, places the character, and runs `frontend` on its session
/// until the player quits.
///
/// # Errors
/// - [`GameError::Spawn`] if the character can't be placed in the room.
/// - [`GameError::Session`] if its session can't be made.
/// - [`GameError::Frontend`] if the frontend stops on a failure.
pub fn play(frontend: Box<dyn Frontend>) -> Result<(), GameError> {
    frontend.run(session()?).map_err(GameError::Frontend)
}

/// The player's session, as `play` hands it to a frontend: the room's world, with the
/// character standing at its spawn point.
///
/// # Errors
/// - [`GameError::Spawn`] if the character can't be placed in the room.
/// - [`GameError::Session`] if its session can't be made.
pub fn session() -> Result<Box<dyn Session>, GameError> {
    let mut world = World::new(dungeon_room());
    let character = world
        .spawn_creature(spawn_point(), physique())
        .map_err(GameError::Spawn)?;
    let session = PlaySession::new(world, character).map_err(GameError::Session)?;
    Ok(Box::new(session))
}
