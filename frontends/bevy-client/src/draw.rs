//! What the client draws: each belief the session's updates tell it of, by belief id, and
//! nothing else (Decision 0095-3).

use std::collections::BTreeMap;

use api::Update;
use bevy::prelude::*;
use form::PlaceForm;
use view::{Belief, BeliefContent, BeliefId, BeliefLocation};

use crate::{
    play::Game,
    screen,
    tiles::{Layout, Rgb, TILE_GAP, TILE_SIZE, room_layout, tile_colour, tile_tops},
};

/// The camera, the room's layout and what has been drawn; `draw` does the drawing.
pub(crate) struct DrawPlugin;

impl Plugin for DrawPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Drawn>()
            .insert_resource(Room(room_layout()))
            .add_systems(Startup, setup_camera);
    }
}

/// Where the room's tiles go on screen and how they are shaded: the client's own layout.
#[derive(Resource)]
pub(crate) struct Room(Layout);

/// What the client has drawn for each belief: its only state (Decision 0095-3). A presence is
/// one marker; a place is its tiles.
#[derive(Resource, Default)]
pub(crate) struct Drawn(BTreeMap<BeliefId, Vec<Entity>>);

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

// THROWAWAY until 3a.6: every presence is drawn as the same 2D marker, and every place as 2D
// tiles.
// Every frame: does what the session's updates say, by belief id: draws a belief, moves a
// presence's marker, redraws a place's tiles, or removes what was drawn. What is drawn comes
// only from the updates, never from the world.
pub(crate) fn draw(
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
