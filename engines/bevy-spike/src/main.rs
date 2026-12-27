mod capture;
mod player;
mod screen;
mod terrain_view;

use std::collections::BTreeMap;

use api::Session;
use bevy::prelude::*;
use game_sim::world::World;
use host::PlaySession;
use quantities::time::TICKS_PER_SECOND;
use terrain_view::{ColumnGrid, Rgb, TILE_GAP, TILE_SIZE, dungeon_room, tile_colour, top_tiles};
use view::{Belief, BeliefId, BeliefLocation};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(capture::CapturePlugin::from_args(std::env::args().skip(1)))
        // The session makes the ticks; captures still step virtual time by this timestep, one
        // a frame (Decision 0079-1).
        .insert_resource(Time::<Fixed>::from_hz(TICKS_PER_SECOND as f64))
        .init_resource::<Drawn>()
        .add_systems(Startup, (setup_camera, setup_room))
        .add_systems(Update, (play, draw).chain())
        .run();
}

// THROWAWAY until 3a.5: `game` builds the session and hands the client an `api::Session`
// (Decision 0020-1, spec 0006).
/// The player's session, which the keys and real time drive (Decision 0095-3).
#[derive(Resource)]
struct Game(Box<dyn Session>);

// THROWAWAY until 3a.4: the client draws terrain regions from updates (Decision 0020-2).
/// The columns the room is drawn on.
#[derive(Resource)]
struct Room {
    grid: ColumnGrid,
}

/// What the spike has drawn for each belief: its only state (Decision 0095-3).
#[derive(Resource, Default)]
struct Drawn(BTreeMap<BeliefId, Entity>);

// --------------------------------------------------
// PRESENTATION
// Convert what the session tells us into Bevy visuals.
// --------------------------------------------------

// Runs once at startup: the 2D camera everything is drawn through.
fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn tile_sprite(color: Color, position: Vec2) -> (Sprite, Transform) {
    (
        Sprite::from_color(color, Vec2::splat(TILE_SIZE - TILE_GAP)),
        Transform::from_xyz(position.x, position.y, 0.0),
    )
}

// THROWAWAY until 3a.4: the client draws terrain regions from updates (Decision 0020-2).
// THROWAWAY until 3a.5: `game` builds the room, spawns the character and builds the session
// (Decision 0020-1).
// Runs once at startup: draws the room's top surfaces through the throwaway adapter in
// `terrain_view` (spec 0003), then moves its terrain into a `World`, spawns the character
// and starts the player's session on it. The tiles come first: `World` keeps its terrain to
// itself. The character's marker comes with the session's first updates.
fn setup_room(mut commands: Commands) {
    let room = dungeon_room();

    for tile in top_tiles(&room.terrain, &room.grid) {
        let Rgb { red, green, blue } = tile_colour(tile.top, room.shading);
        let position = screen::tile_to_screen(&room.grid, &tile);

        commands.spawn(tile_sprite(Color::srgb(red, green, blue), position));
    }

    let mut world = World::new(room.terrain);
    let character = world
        .spawn_creature(player::spawn_point(), player::physique())
        .expect("the spawn point is on the room's open floor");
    let session = PlaySession::new(world, character).expect("the character was just spawned");

    commands.insert_resource(Game(Box::new(session)));
    commands.insert_resource(Room { grid: room.grid });
}

// THROWAWAY until 3a.5: `bevy-client` reads the keys and drives the session it is given.
// Every frame: the held keys tell the character what to do, then the frame's time passes.
// The command comes first, so the ticks this frame runs act on this frame's keys. Virtual
// time is real time while playing, and one fixed timestep a frame while capturing.
fn play(keys: Res<ButtonInput<KeyCode>>, time: Res<Time>, mut game: ResMut<Game>) {
    game.0.command(player::command_from(&keys));
    game.0.advance(time.delta());
}

// THROWAWAY until 3a.6: every belief is drawn as the same 2D marker.
// Every frame: does what the session's updates say, by belief id: adds a marker, moves one,
// or removes one. Where a marker is comes only from the updates, never from the world.
fn draw(
    mut commands: Commands,
    mut game: ResMut<Game>,
    room: Res<Room>,
    mut drawn: ResMut<Drawn>,
    mut transforms: Query<&mut Transform>,
) {
    for update in game.0.updates() {
        match update {
            api::Update::Add(belief) => {
                let marker = commands.spawn(marker_at(on_screen(&room, &belief))).id();
                drawn.0.insert(belief.id, marker);
            }
            api::Update::Change(belief) => {
                let marker = drawn.0.get(&belief.id).copied();
                if let Some(mut transform) = marker.and_then(|e| transforms.get_mut(e).ok()) {
                    let at = on_screen(&room, &belief);
                    transform.translation.x = at.x;
                    transform.translation.y = at.y;
                }
            }
            api::Update::Remove(id) => {
                if let Some(marker) = drawn.0.remove(&id) {
                    commands.entity(marker).despawn();
                }
            }
        }
    }
}

/// Where `belief` places its thing on screen.
fn on_screen(room: &Room, belief: &Belief) -> Vec2 {
    let BeliefLocation::At { at, .. } = belief.location;
    screen::world_to_screen(&room.grid, at)
}

/// The marker for a belief, drawn above the tiles at `at`.
fn marker_at(at: Vec2) -> (Sprite, Transform) {
    (
        Sprite::from_color(Color::srgb(0.95, 0.78, 0.20), Vec2::splat(TILE_SIZE * 0.65)),
        Transform::from_xyz(at.x, at.y, 10.0),
    )
}
