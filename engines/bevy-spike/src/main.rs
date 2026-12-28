mod player;
mod room;

use std::process::ExitCode;

use api::Frontend;
use bevy_client::BevyClient;
use game_sim::world::World;
use host::PlaySession;

// THROWAWAY until 3a.5: the `sundered-sight` binary runs `game::play` on the client, and the
// spike goes. Until then it builds its own session and runs the client on it.
fn main() -> ExitCode {
    let mut world = World::new(room::dungeon_room());
    let character = world
        .spawn_creature(player::spawn_point(), player::physique())
        .expect("the spawn point is on the room's open floor");
    let session = PlaySession::new(world, character).expect("the character was just spawned");
    let client = Box::new(BevyClient::from_args(std::env::args().skip(1)));
    match client.run(Box::new(session)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
