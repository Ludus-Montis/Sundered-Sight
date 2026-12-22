mod capture;
mod player;
mod screen;
mod terrain_view;

use bevy::prelude::*;
use game_sim::world::{EntityId, World};
use quantities::time::TICKS_PER_SECOND;
use terrain_view::{ColumnGrid, Rgb, TILE_GAP, TILE_SIZE, dungeon_room, tile_colour, top_tiles};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(capture::CapturePlugin::from_args(std::env::args().skip(1)))
        .insert_resource(Time::<Fixed>::from_hz(TICKS_PER_SECOND as f64))
        .add_systems(Startup, (setup_camera, setup_room))
        .add_systems(FixedUpdate, step_world)
        .add_systems(Update, draw_player)
        .run();
}

// THROWAWAY until 3a: `game` builds the world and `play` holds it; the client gets an
// `api::Session` instead (Decision 0020-1).
/// The simulated room, the character the keys steer, and the columns it is drawn on.
#[derive(Resource)]
struct Sim {
    world: World,
    player: EntityId,
    grid: ColumnGrid,
}

/// The sprite that shows where the player's character is.
#[derive(Component)]
struct PlayerMarker;

// --------------------------------------------------
// PRESENTATION
// Convert our world data into Bevy visuals.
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

// THROWAWAY until 3a: the client draws terrain regions from updates, and `game` builds
// the room and spawns the player (Decisions 0020-1, 0020-2).
// Runs once at startup: draws the room's top surfaces through the throwaway adapter in
// `terrain_view` (spec 0003), then moves its terrain into a `World` and spawns the player.
// The tiles come first: `World` keeps its terrain to itself.
fn setup_room(mut commands: Commands) {
    let room = dungeon_room();

    for tile in top_tiles(&room.terrain, &room.grid) {
        let Rgb { red, green, blue } = tile_colour(tile.top, room.shading);
        let position = screen::tile_to_screen(&room.grid, &tile);

        commands.spawn(tile_sprite(Color::srgb(red, green, blue), position));
    }

    let mut world = World::new(room.terrain);
    let player = world
        .spawn_creature(player::spawn_point(), player::physique())
        .expect("the spawn point is on the room's open floor");

    commands.spawn((
        PlayerMarker,
        Sprite::from_color(Color::srgb(0.95, 0.78, 0.20), Vec2::splat(TILE_SIZE * 0.65)),
        Transform::from_xyz(0.0, 0.0, 10.0),
    ));
    commands.insert_resource(Sim {
        world,
        player,
        grid: room.grid,
    });
}

// THROWAWAY until 3a: the client sends commands and calls `session.advance(elapsed)`;
// `play` turns real time into ticks (Decision 0020-2).
// Every fixed tick, 30 a second: the held keys set the player's intent, then the world
// steps. Both in one tick, so no key press misses a step.
fn step_world(keys: Res<ButtonInput<KeyCode>>, mut sim: ResMut<Sim>) {
    let player = sim.player;
    sim.world
        .set_intent(player, player::intent_from(&keys))
        .expect("the player was spawned at startup and nothing removes it");
    sim.world.step();
}

// THROWAWAY until 3a: the client draws the character's believed position from
// `updates()`, by id, not the truth from `World` (Decision 0020-2).
// Every frame: moves the marker to where the world says the player stands.
fn draw_player(sim: Res<Sim>, mut markers: Query<&mut Transform, With<PlayerMarker>>) {
    let Some(position) = sim.world.position_of(sim.player) else {
        return;
    };
    let on_screen = screen::world_to_screen(&sim.grid, position);
    for mut transform in &mut markers {
        transform.translation.x = on_screen.x;
        transform.translation.y = on_screen.y;
    }
}
