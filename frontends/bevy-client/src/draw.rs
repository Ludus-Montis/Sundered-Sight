//! What the client draws: each belief the session's updates tell it of, by belief id, and
//! nothing else (Decision 0095-3). A place is its region's mesh (Decision 0117-2), a
//! presence a 3D marker, lit by one directional light.

use std::collections::BTreeMap;

use api::Update;
use bevy::prelude::*;
use form::PlaceForm;
use view::{Belief, BeliefContent, BeliefId, BeliefLocation};

use crate::{
    axes::bevy_position,
    cue::{self, CueMesh},
    known::{Known, Pinged, Touched},
    looks::Looks,
    pattern::{Pattern, pattern},
    play::Game,
    terrain_mesh::drawn,
    terrain_pattern::{TerrainMaterial, TerrainPattern, terrain_material},
};

/// The camera, the light, what everything is drawn with, and what has been drawn; `draw`
/// does the drawing.
pub(crate) struct DrawPlugin;

impl Plugin for DrawPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Drawn>()
            .add_systems(Startup, (setup_scene, setup_assets));
    }
}

/// What the client has drawn for each belief: its only state (Decision 0095-3). A presence is
/// one marker; a place is its region's mesh, or nothing if the region holds no surface.
#[derive(Resource, Default)]
pub(crate) struct Drawn(BTreeMap<BeliefId, Vec<Entity>>);

/// Marks a mesh drawn for a belief with what a ping that hits it has hit.
#[derive(Component)]
pub(crate) struct Pingable(pub(crate) Pinged);

/// Marks the character's marker, which the camera follows. Its transform is at the feet.
// THROWAWAY until slice 4: the only presence is the character's own (spec 0006, 3a.6).
#[derive(Component)]
pub(crate) struct Character;

/// What the terrain and the marker are drawn with, made once.
#[derive(Resource)]
pub(crate) struct DrawAssets {
    terrain: Handle<TerrainMaterial>,
    marker: Handle<Mesh>,
    marker_material: Handle<StandardMaterial>,
}

/// The marker's capsule: 0.25 m round, 1.75 m tall in all, so its centre stands this high.
const MARKER_RADIUS: f32 = 0.25;
const MARKER_LENGTH: f32 = 1.25;
const MARKER_CENTRE: f32 = MARKER_RADIUS + MARKER_LENGTH / 2.0;

// Runs once at startup: the camera everything is seen through, placed each frame by
// `camera::follow`, and the room's one light.
fn setup_scene(mut commands: Commands) {
    commands.spawn((Camera3d::default(), Transform::default()));
    // THROWAWAY until slice 4: light becomes part of the world, and sight is limited by it.
    // A sun from the south-west, 45 degrees up, casting shadows so a step stands out from the
    // floor; and a dim fill from the north-east, without shadows, so what lies in shadow
    // keeps its colour and its faces still differ.
    commands.spawn((
        DirectionalLight {
            illuminance: 5_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        // From the world's (-6, -9, 10.8) toward the origin, in Bevy's axes.
        Transform::from_xyz(-6.0, 10.8, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 1_500.0,
            ..default()
        },
        // From the world's (6, 9, 6) toward the origin.
        Transform::from_xyz(6.0, 6.0, -9.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

// Runs once at startup: the materials and the marker's mesh, shared by everything drawn.
fn setup_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut terrain: ResMut<Assets<TerrainMaterial>>,
) {
    commands.insert_resource(DrawAssets {
        terrain: terrain.add(terrain_material(TerrainPattern::default())),
        marker: meshes.add(Capsule3d::new(MARKER_RADIUS, MARKER_LENGTH)),
        marker_material: materials.add(Color::srgb(0.76, 0.07, 0.12)),
    });
}

/// What `draw` keeps up to date besides what it draws: the readings the probe and the pattern
/// read, what a cue is drawn with, and the terrain already drawn, to pattern again.
type Patching<'w, 's> = (
    ResMut<'w, Known>,
    Res<'w, CueMesh>,
    ResMut<'w, Assets<StandardMaterial>>,
    Query<'w, 's, (&'static Looks, &'static Mesh3d)>,
);

// Every frame: does what the session's updates say, by belief id: draws a belief, moves a
// presence's marker, redraws a place's mesh, or removes what was drawn; holds each reading for
// the probe, cues a patch that stood out, and patterns again the terrain already drawn that a
// changed reading touches. Every reading is held first, so a place drawn this frame is
// patterned by all of them. What is drawn comes only from the updates, never from the world.
pub(crate) fn draw(
    mut commands: Commands,
    mut game: ResMut<Game>,
    mut drawn: ResMut<Drawn>,
    assets: Res<DrawAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut markers: Query<&mut Transform, With<Character>>,
    (mut known, cue_mesh, mut materials, terrain): Patching,
) {
    let updates = game.0.updates();
    let touched = updates
        .iter()
        .map(|update| known.apply(update))
        .collect::<Vec<_>>();
    repattern(&terrain, &mut meshes, &known, &touched);
    for update in updates {
        match update {
            Update::Add(belief) => {
                if let BeliefContent::Patch {
                    location: BeliefLocation::At { at, .. },
                    stood_out: true,
                    ..
                } = &belief.content
                {
                    cue::show(&mut commands, &cue_mesh, &mut materials, *at);
                }
                let entities = spawn_for(&mut commands, (&assets, &known), &mut meshes, &belief);
                drawn.0.insert(belief.id, entities);
            }
            Update::Change(belief) => match &belief.content {
                BeliefContent::Presence { location } => {
                    let marker = drawn.0.get(&belief.id).and_then(|e| e.first().copied());
                    if let Some(mut transform) = marker.and_then(|e| markers.get_mut(e).ok()) {
                        transform.translation = feet(*location);
                    }
                }
                BeliefContent::Place(_) => {
                    despawn_all(&mut commands, drawn.0.remove(&belief.id));
                    let entities =
                        spawn_for(&mut commands, (&assets, &known), &mut meshes, &belief);
                    drawn.0.insert(belief.id, entities);
                }
                // Patches, looks and stretches are drawn through the terrain's pattern, by
                // `repattern`.
                BeliefContent::Patch { .. }
                | BeliefContent::Look { .. }
                | BeliefContent::Stretch { .. } => {}
            },
            Update::Remove(id) => despawn_all(&mut commands, drawn.0.remove(&id)),
        }
    }
}

/// Draws `belief`: a presence as its marker, standing at its feet, and a place as its
/// region's mesh, patterned by what is `known`, or nothing for a region with no surface. A
/// patch, look or stretch draws nothing of its own.
///
/// Cost: a place meshes its region (Decision 0117-2) and adds one mesh asset; only when it
/// is added or changed, never on a quiet frame.
fn spawn_for(
    commands: &mut Commands,
    (assets, known): (&DrawAssets, &Known),
    meshes: &mut Assets<Mesh>,
    belief: &Belief,
) -> Vec<Entity> {
    match &belief.content {
        BeliefContent::Presence { location } => {
            let marker = commands
                .spawn((
                    Character,
                    Transform::from_translation(feet(*location)),
                    Visibility::default(),
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Pingable(Pinged::Creature),
                        Mesh3d(assets.marker.clone()),
                        MeshMaterial3d(assets.marker_material.clone()),
                        Transform::from_xyz(0.0, MARKER_CENTRE, 0.0),
                    ));
                })
                .id();
            vec![marker]
        }
        BeliefContent::Place(PlaceForm::Region(volume)) => {
            let (mesh, looks) = drawn(volume, known);
            if mesh.count_vertices() == 0 {
                return Vec::new();
            }
            let terrain = commands
                .spawn((
                    Pingable(Pinged::Surface),
                    looks,
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(assets.terrain.clone()),
                ))
                .id();
            vec![terrain]
        }
        BeliefContent::Patch { .. }
        | BeliefContent::Look { .. }
        | BeliefContent::Stretch { .. } => Vec::new(),
    }
}

/// Patterns again each region already drawn that `touched` names (spec 0130, 3b.3c settled
/// point 3): rewrites its mesh's two UV buffers in place, never meshing it again.
///
/// Cost: per region touched, one reading found a quad, as [`pattern`] costs, and its two UV
/// buffers replaced; only on a frame whose updates change a patch, look or stretch.
fn repattern(
    terrain: &Query<(&Looks, &Mesh3d)>,
    meshes: &mut Assets<Mesh>,
    known: &Known,
    touched: &[Touched],
) {
    let is_touched = |looks: &Looks| {
        touched.iter().any(|touched| match touched {
            Touched::Nothing => false,
            Touched::Regions(regions) => regions.contains(&looks.region()),
            Touched::Look(look) => looks.holds(look),
        })
    };
    for (looks, mesh) in terrain.iter().filter(|(looks, _)| is_touched(looks)) {
        let Pattern { uv_0, uv_1 } = pattern(looks, known);
        // `mut` is needed where `get_mut` returns a guard, not a plain `&mut` (the spike's note).
        if let Some(mut mesh) = meshes.get_mut(&mesh.0) {
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv_0);
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, uv_1);
        }
    }
}

/// Removes everything drawn for one belief, a marker's capsule with it.
fn despawn_all(commands: &mut Commands, entities: Option<Vec<Entity>>) {
    for entity in entities.into_iter().flatten() {
        commands.entity(entity).despawn();
    }
}

/// Where a presence believed at `location` stands, in Bevy's axes.
fn feet(location: BeliefLocation) -> Vec3 {
    let BeliefLocation::At { at, .. } = location;
    bevy_position(at)
}
