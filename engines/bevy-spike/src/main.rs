mod capture;
mod terrain_view;

use bevy::prelude::*;
use terrain_view::{Rgb, Room, TILE_GAP, TILE_SIZE, Tile, dungeon_room, tile_colour, top_tiles};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(capture::CapturePlugin)
        .add_systems(Startup, (setup_camera, setup_terrain_room))
        .run();
}

// Where the terrain room is centred on screen.
const ROOM_CENTRE: Vec2 = Vec2::ZERO;

// How far tile `index` of `count` sits from the middle of its row or column, in pixels.
fn offset_from_middle(index: f32, count: f32) -> f32 {
    (index - (count - 1.0) / 2.0) * TILE_SIZE
}

// Room rows run up the screen, along the world's +Y.
fn room_tile_to_screen(room: &Room, tile: &Tile) -> Vec2 {
    ROOM_CENTRE
        + Vec2::new(
            offset_from_middle(tile.column as f32, room.grid.columns as f32),
            offset_from_middle(tile.row as f32, room.grid.rows as f32),
        )
}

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

// Runs once at startup: draws the terrain room's top surfaces through the throwaway
// adapter in `terrain_view` (spec 0003), which reads simulation truth directly.
fn setup_terrain_room(mut commands: Commands) {
    let room = dungeon_room();

    for tile in top_tiles(&room.terrain, &room.grid) {
        let Rgb { red, green, blue } = tile_colour(tile.top, room.shading);
        let position = room_tile_to_screen(&room, &tile);

        commands.spawn(tile_sprite(Color::srgb(red, green, blue), position));
    }
}
