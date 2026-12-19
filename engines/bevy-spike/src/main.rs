mod capture;
mod terrain_view;
mod world;

use bevy::prelude::*;
use terrain_view::{Rgb, Room, Tile, dungeon_room, tile_colour, top_tiles};
use world::{Cell, Direction, Map, TILE_GAP, TILE_SIZE, TerrainType, WorldPosition, try_move};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(capture::CapturePlugin)
        .init_resource::<MovementRepeat>()
        .add_systems(Startup, (setup_map, setup_terrain_room))
        .add_systems(Update, move_player)
        .run();
}

// Where the forest clearing and the terrain room are centred, side by side on screen.
const FOREST_CENTRE: Vec2 = Vec2::new(-250.0, 0.0);
const ROOM_CENTRE: Vec2 = Vec2::new(370.0, 0.0);

// How far tile `index` of `count` sits from the middle of its row or column, in pixels.
fn offset_from_middle(index: f32, count: f32) -> f32 {
    (index - (count - 1.0) / 2.0) * TILE_SIZE
}

// Forest map rows run down the screen.
fn grid_to_screen(width: usize, height: usize, x: i32, y: i32) -> Vec2 {
    FOREST_CENTRE
        + Vec2::new(
            offset_from_middle(x as f32, width as f32),
            -offset_from_middle(y as f32, height as f32),
        )
}

// Room rows run up the screen, along the world's +Y.
fn room_tile_to_screen(room: &Room, tile: &Tile) -> Vec2 {
    ROOM_CENTRE
        + Vec2::new(
            offset_from_middle(tile.column as f32, room.grid.columns as f32),
            offset_from_middle(tile.row as f32, room.grid.rows as f32),
        )
}

#[derive(Resource)]
struct PrototypeState {
    map: Map,
    player_position: WorldPosition,
}

#[derive(Component)]
struct PlayerVisual;

#[derive(Resource)]
struct MovementRepeat {
    active_direction: Option<Direction>,
    initial_delay: Timer,
    repeat_interval: Timer,
}

impl Default for MovementRepeat {
    fn default() -> Self {
        Self {
            active_direction: None,
            initial_delay: Timer::from_seconds(0.35, TimerMode::Once),
            repeat_interval: Timer::from_seconds(0.16, TimerMode::Repeating),
        }
    }
}

// --------------------------------------------------
// PRESENTATION
// Convert our world data into Bevy visuals.
// --------------------------------------------------

fn terrain_color(cell: Cell) -> Color {
    match cell.terrain {
        TerrainType::Grass => Color::srgb(0.22, 0.43, 0.23),

        TerrainType::Tree => Color::srgb(0.07, 0.23, 0.12),

        TerrainType::Water => Color::srgb(0.10, 0.32, 0.56),

        TerrainType::Rock if cell.ground_z > 0 => Color::srgb(0.67, 0.66, 0.60),

        TerrainType::Rock => Color::srgb(0.38, 0.39, 0.38),

        TerrainType::Boundary => Color::srgb(0.12, 0.12, 0.13),
    }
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

// Runs once when the application starts.
fn setup_map(mut commands: Commands) {
    // Create the camera.
    commands.spawn(Camera2d);

    // Create our map data.
    let map = Map::forest_clearing();

    // Render each cell.
    for (index, cell) in map.cells.iter().enumerate() {
        // Convert the flat index into grid coordinates.
        let column = index % map.width;
        let row = index / map.width;

        let position = grid_to_screen(map.width, map.height, column as i32, row as i32);

        let color = terrain_color(*cell);

        commands.spawn(tile_sprite(color, position));
    }

    // Our starting position in the world.
    let player_position = WorldPosition {
        x: 7,
        y: 5,
        elevation: 0,
    };

    // Convert to screen coordinates.
    let screen_position =
        grid_to_screen(map.width, map.height, player_position.x, player_position.y);

    // Create the player's visual entity.
    commands.spawn((
        PlayerVisual,
        Sprite::from_color(Color::srgb(0.95, 0.78, 0.20), Vec2::splat(TILE_SIZE * 0.65)),
        Transform::from_xyz(screen_position.x, screen_position.y, 10.0),
    ));

    // Keep our map and player position available.
    commands.insert_resource(PrototypeState {
        map,
        player_position,
    });
}

fn just_pressed_direction(keyboard: &ButtonInput<KeyCode>) -> Option<Direction> {
    if keyboard.just_pressed(KeyCode::KeyW) || keyboard.just_pressed(KeyCode::ArrowUp) {
        Some(Direction::North)
    } else if keyboard.just_pressed(KeyCode::KeyS) || keyboard.just_pressed(KeyCode::ArrowDown) {
        Some(Direction::South)
    } else if keyboard.just_pressed(KeyCode::KeyA) || keyboard.just_pressed(KeyCode::ArrowLeft) {
        Some(Direction::West)
    } else if keyboard.just_pressed(KeyCode::KeyD) || keyboard.just_pressed(KeyCode::ArrowRight) {
        Some(Direction::East)
    } else {
        None
    }
}

fn direction_is_pressed(keyboard: &ButtonInput<KeyCode>, direction: Direction) -> bool {
    match direction {
        Direction::North => keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp),
        Direction::South => keyboard.pressed(KeyCode::KeyS) || keyboard.pressed(KeyCode::ArrowDown),
        Direction::West => keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft),
        Direction::East => keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight),
    }
}

fn move_player(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    mut repeat: ResMut<MovementRepeat>,
    mut state: ResMut<PrototypeState>,
    mut player_visuals: Query<&mut Transform, With<PlayerVisual>>,
) {
    // Give newly pressed directions priority.
    let newly_pressed = just_pressed_direction(&keyboard);

    // Otherwise, continue the existing direction if held.
    // If that was released, look for another held direction.
    let direction = newly_pressed
        .or_else(|| {
            repeat
                .active_direction
                .filter(|d| direction_is_pressed(&keyboard, *d))
        })
        .or_else(|| {
            [
                Direction::North,
                Direction::South,
                Direction::West,
                Direction::East,
            ]
            .into_iter()
            .find(|d| direction_is_pressed(&keyboard, *d))
        });

    let Some(direction) = direction else {
        // No movement keys held. Reset repeat state.
        repeat.active_direction = None;
        repeat.initial_delay.reset();
        repeat.repeat_interval.reset();
        return;
    };

    // Has the direction changed?
    let direction_changed = repeat.active_direction != Some(direction);

    // Decide whether another movement action should happen.
    let should_move = if newly_pressed.is_some() || direction_changed {
        // Immediate movement on initial press or direction change.
        repeat.active_direction = Some(direction);
        repeat.initial_delay.reset();
        repeat.repeat_interval.reset();

        true
    } else if !repeat.initial_delay.is_finished() {
        // Still waiting for the initial repeat delay.
        repeat.initial_delay.tick(time.delta());

        if repeat.initial_delay.just_finished() {
            repeat.repeat_interval.reset();
            true
        } else {
            false
        }
    } else {
        // Initial delay has passed. Use repeating timer.
        repeat.repeat_interval.tick(time.delta());
        repeat.repeat_interval.just_finished()
    };

    if !should_move {
        return;
    }

    // Ask the world rules to resolve movement.
    let Ok(new_position) = try_move(&state.map, state.player_position, direction) else {
        return;
    };

    // Update the world position.
    state.player_position = new_position;

    // Update the presentation.
    let screen_position = grid_to_screen(
        state.map.width,
        state.map.height,
        new_position.x,
        new_position.y,
    );

    for mut transform in &mut player_visuals {
        transform.translation.x = screen_position.x;
        transform.translation.y = screen_position.y;
    }
}
