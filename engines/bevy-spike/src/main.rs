mod player;
mod room;

use std::collections::BTreeMap;

use api::{Session, Update};
use bevy::prelude::*;
use bevy_client::{
    keys::command_from,
    screen,
    tiles::{Layout, Rgb, TILE_GAP, TILE_SIZE, room_layout, tile_colour, tile_tops},
};
use form::PlaceForm;
use game_sim::world::World;
use host::PlaySession;
use quantities::time::TICKS_PER_SECOND;
use view::{Belief, BeliefContent, BeliefId, BeliefLocation};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(bevy_client::capture::CapturePlugin::from_args(
            std::env::args().skip(1),
        ))
        // The session makes the ticks; captures still step virtual time by this timestep, one
        // a frame (Decision 0079-1).
        .insert_resource(Time::<Fixed>::from_hz(TICKS_PER_SECOND as f64))
        .init_resource::<Drawn>()
        .insert_resource(Room(room_layout()))
        .add_systems(Startup, (setup_camera, setup_session))
        .add_systems(Update, (play, draw).chain())
        .run();
}

// THROWAWAY until 3a.5: `game` builds the session and hands the client an `api::Session`
// (Decision 0020-1, spec 0006).
/// The player's session, which the keys and real time drive (Decision 0095-3).
#[derive(Resource)]
struct Game(Box<dyn Session>);

/// Where the room's tiles go on screen and how they are shaded: the client's own layout.
#[derive(Resource)]
struct Room(Layout);

/// What the spike has drawn for each belief: its only state (Decision 0095-3). A presence is
/// one marker; a place is its tiles.
#[derive(Resource, Default)]
struct Drawn(BTreeMap<BeliefId, Vec<Entity>>);

// --------------------------------------------------
// PRESENTATION
// Convert what the session tells us into Bevy visuals.
// --------------------------------------------------

// Runs once at startup: the 2D camera everything is drawn through.
fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// A tile at `position` on screen, layered by `height` so a higher top is drawn over a lower
/// one; the character's marker stays above every tile.
fn tile_sprite(color: Color, position: Vec2, height: f32) -> (Sprite, Transform) {
    (
        Sprite::from_color(color, Vec2::splat(TILE_SIZE - TILE_GAP)),
        Transform::from_xyz(position.x, position.y, height),
    )
}

// THROWAWAY until 3a.5: `game` builds the room, spawns the character and builds the session
// (Decision 0020-1).
// Runs once at startup: builds a `World` on the room's terrain, spawns the character and
// starts the player's session on it. Nothing is drawn here: the room's tiles and the
// character's marker both come with the session's first updates (spec 0006, 3a.4).
fn setup_session(mut commands: Commands) {
    let mut world = World::new(room::dungeon_room());
    let character = world
        .spawn_creature(player::spawn_point(), player::physique())
        .expect("the spawn point is on the room's open floor");
    let session = PlaySession::new(world, character).expect("the character was just spawned");

    commands.insert_resource(Game(Box::new(session)));
}

// THROWAWAY until 3a.5: `bevy-client` reads the keys and drives the session it is given.
// Every frame: the held keys tell the character what to do, then the frame's time passes.
// The command comes first, so the ticks this frame runs act on this frame's keys. Virtual
// time is real time while playing, and one fixed timestep a frame while capturing.
fn play(keys: Res<ButtonInput<KeyCode>>, time: Res<Time>, mut game: ResMut<Game>) {
    game.0.command(command_from(&keys));
    game.0.advance(time.delta());
}

// THROWAWAY until 3a.6: every presence is drawn as the same 2D marker, and every place as 2D
// tiles.
// Every frame: does what the session's updates say, by belief id: draws a belief, moves a
// presence's marker, redraws a place's tiles, or removes what was drawn. What is drawn comes
// only from the updates, never from the world.
fn draw(
    mut commands: Commands,
    mut game: ResMut<Game>,
    room: Res<Room>,
    mut drawn: ResMut<Drawn>,
    mut transforms: Query<&mut Transform>,
) {
    for update in game.0.updates() {
        match update {
            Update::Add(belief) => {
                let entities = spawn_for(&mut commands, &room.0, &belief);
                drawn.0.insert(belief.id, entities);
            }
            Update::Change(belief) => match &belief.content {
                BeliefContent::Presence { location } => {
                    let marker = drawn.0.get(&belief.id).and_then(|e| e.first().copied());
                    if let Some(mut transform) = marker.and_then(|e| transforms.get_mut(e).ok()) {
                        let at = on_screen(&room.0, *location);
                        transform.translation.x = at.x;
                        transform.translation.y = at.y;
                    }
                }
                BeliefContent::Place(_) => {
                    despawn_all(&mut commands, drawn.0.remove(&belief.id));
                    let entities = spawn_for(&mut commands, &room.0, &belief);
                    drawn.0.insert(belief.id, entities);
                }
            },
            Update::Remove(id) => despawn_all(&mut commands, drawn.0.remove(&id)),
        }
    }
}

/// Draws `belief`: a presence as its marker, a place as a tile for each of its tops at a tile
/// centre, a higher top over a lower.
fn spawn_for(commands: &mut Commands, layout: &Layout, belief: &Belief) -> Vec<Entity> {
    match &belief.content {
        BeliefContent::Presence { location } => {
            vec![commands.spawn(marker_at(on_screen(layout, *location))).id()]
        }
        BeliefContent::Place(PlaceForm::Region(volume)) => tile_tops(volume, &layout.grid)
            .iter()
            .map(|top| {
                let Rgb { red, green, blue } = tile_colour(top, layout.shading);
                let at = screen::world_to_screen(&layout.grid, top.at);
                let height = top.at.z.metres() as f32;
                commands
                    .spawn(tile_sprite(Color::srgb(red, green, blue), at, height))
                    .id()
            })
            .collect(),
    }
}

/// Removes everything drawn for one belief.
fn despawn_all(commands: &mut Commands, entities: Option<Vec<Entity>>) {
    for entity in entities.into_iter().flatten() {
        commands.entity(entity).despawn();
    }
}

/// Where a presence believed at `location` is drawn on screen.
fn on_screen(layout: &Layout, location: BeliefLocation) -> Vec2 {
    let BeliefLocation::At { at, .. } = location;
    screen::world_to_screen(&layout.grid, at)
}

/// The marker for a belief, drawn above the tiles at `at`.
fn marker_at(at: Vec2) -> (Sprite, Transform) {
    (
        Sprite::from_color(Color::srgb(0.95, 0.78, 0.20), Vec2::splat(TILE_SIZE * 0.65)),
        Transform::from_xyz(at.x, at.y, 10.0),
    )
}
