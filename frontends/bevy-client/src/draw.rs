//! What the client draws: each belief the session's updates tell it of, by belief id, and
//! nothing else (Decision 0095-3). A place is its region's mesh (Decision 0117-2), a
//! presence a 3D marker, lit by one directional light.

use std::collections::BTreeMap;

use api::Update;
use bevy::{prelude::*, render::storage::ShaderBuffer};
use form::PlaceForm;
use view::{Belief, BeliefContent, BeliefId, BeliefLocation};

use crate::{
    axes::bevy_position,
    cue::{self, CueMesh},
    development_line::DevelopmentLine,
    known::{Known, Pinged},
    pattern::{LookValues, Values},
    play::Game,
    surface_pattern::{PatternTuning, SurfaceMaterial, surface_material},
    terrain_mesh::drawn,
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

/// Marks a creature's mesh with its presence's belief, so a ping can read what was made out of
/// it from what is known (Decision 0169-3).
#[derive(Component)]
pub(crate) struct PresenceOf(pub(crate) BeliefId);

/// Marks the character's marker, which the camera follows. Its transform is at the feet.
// THROWAWAY until slice 4: the only presence is the character's own (spec 0006, 3a.6).
#[derive(Component)]
pub(crate) struct Character;

/// What the terrain and the marker are drawn with, made once.
#[derive(Resource)]
pub(crate) struct DrawAssets {
    terrain: Handle<SurfaceMaterial>,
    /// Every look's values, as the terrain's material reads them (Decision 0169-7).
    looks: Handle<ShaderBuffer>,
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

/// The assets `setup_assets` adds to.
type Adding<'w> = (
    ResMut<'w, Assets<Mesh>>,
    ResMut<'w, Assets<StandardMaterial>>,
    ResMut<'w, Assets<SurfaceMaterial>>,
    ResMut<'w, Assets<ShaderBuffer>>,
);

// Runs once at startup: the materials and the marker's mesh, shared by everything drawn, and
// the look values the terrain's material reads, starting with a look of nothing shown.
fn setup_assets(
    mut commands: Commands,
    (mut meshes, mut materials, mut terrain, mut buffers): Adding,
) {
    let values = LookValues::default();
    let looks = buffers.add(ShaderBuffer::from(values.values().to_vec()));
    commands.insert_resource(values);
    commands.insert_resource(DrawAssets {
        terrain: terrain.add(surface_material(PatternTuning::default(), looks.clone())),
        looks,
        marker: meshes.add(Capsule3d::new(MARKER_RADIUS, MARKER_LENGTH)),
        marker_material: materials.add(Color::srgb(0.76, 0.07, 0.12)),
    });
}

/// What `draw` keeps up to date besides what it draws: the readings the probe reads, and what
/// a cue is drawn with.
/// What `draw` moves or rewrites in place: the characters' markers, and the development line.
type Shown<'w, 's> = (
    Query<'w, 's, &'static mut Transform, With<Character>>,
    Query<'w, 's, &'static mut Text, With<DevelopmentLine>>,
);

type Cueing<'w> = (
    ResMut<'w, Known>,
    Res<'w, CueMesh>,
    ResMut<'w, Assets<StandardMaterial>>,
    ResMut<'w, LookValues>,
);

// Every frame: does what the session's updates say, by belief id: draws a belief, moves a
// presence's marker, redraws a place's mesh, or removes what was drawn, and shows the
// development line (THROWAWAY, spec 0184 R13); holds each reading for
// the probe, and cues a patch that stood out. A surface is drawn as it looks, so no reading
// redraws it (Decision 0130-10). What is drawn comes only from the updates, never from the
// world.
pub(crate) fn draw(
    mut commands: Commands,
    mut game: ResMut<Game>,
    mut drawn: ResMut<Drawn>,
    assets: Res<DrawAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    (mut markers, mut development): Shown,
    (mut known, cue_mesh, mut materials, mut looks): Cueing,
) {
    for update in game.0.updates() {
        known.apply(&update);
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
                let entities =
                    spawn_for(&mut commands, (&assets, &mut meshes, &mut looks), &belief);
                drawn.0.insert(belief.id, entities);
            }
            Update::Change(belief) => match &belief.content {
                BeliefContent::Presence { location, .. } => {
                    let marker = drawn.0.get(&belief.id).and_then(|e| e.first().copied());
                    if let Some(mut transform) = marker.and_then(|e| markers.get_mut(e).ok()) {
                        transform.translation = feet(*location);
                    }
                }
                BeliefContent::Place(_) => {
                    despawn_all(&mut commands, drawn.0.remove(&belief.id));
                    let entities =
                        spawn_for(&mut commands, (&assets, &mut meshes, &mut looks), &belief);
                    drawn.0.insert(belief.id, entities);
                }
                // Patches and looks are held for the probe; a surface is drawn as it looks.
                BeliefContent::Patch { .. } | BeliefContent::Look { .. } => {}
            },
            Update::Remove(id) => despawn_all(&mut commands, drawn.0.remove(&id)),
            Update::Development(line) => {
                for mut text in &mut development {
                    text.0.clone_from(&line);
                }
            }
            // The character's figure is drawn from its pose in spec 0184's PR 8 (R26); until
            // then its capsule marker stands for it.
            Update::Pose { .. } => {}
        }
    }
}

/// Draws `belief`: a presence as its marker, standing at its feet, and a place as its
/// region's mesh, patterned by each face's look, or nothing for a region with no surface. A
/// patch or look draws nothing of its own.
///
/// Cost: a place meshes its region (Decision 0117-2), adds one mesh asset and holds any look
/// not drawn before; only when it is added or changed, never on a quiet frame.
fn spawn_for(
    commands: &mut Commands,
    (assets, meshes, looks): (&DrawAssets, &mut Assets<Mesh>, &mut LookValues),
    belief: &Belief,
) -> Vec<Entity> {
    match &belief.content {
        BeliefContent::Presence { location, .. } => {
            let marker = commands
                .spawn((
                    Character,
                    Transform::from_translation(feet(*location)),
                    Visibility::default(),
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Pingable(Pinged::Creature),
                        PresenceOf(belief.id),
                        Mesh3d(assets.marker.clone()),
                        MeshMaterial3d(assets.marker_material.clone()),
                        Transform::from_xyz(0.0, MARKER_CENTRE, 0.0),
                    ));
                })
                .id();
            vec![marker]
        }
        BeliefContent::Place(PlaceForm::Region(volume)) => {
            let (mesh, faces) = drawn(volume, looks);
            if mesh.count_vertices() == 0 {
                return Vec::new();
            }
            let terrain = commands
                .spawn((
                    Pingable(Pinged::Surface),
                    faces,
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(assets.terrain.clone()),
                ))
                .id();
            vec![terrain]
        }
        BeliefContent::Patch { .. } | BeliefContent::Look { .. } => Vec::new(),
    }
}

// Every frame, after `draw`: appends the values of any look drawn for the first time to the
// buffer the terrain's material reads, so a face's index finds them. The buffer grows without
// the material being made again (Bevy's `ShaderBuffer`).
//
// Cost: two asset lookups on a quiet frame, no allocation; a new look appends its 16 bytes, and
// the buffer is uploaded again whole, only when looks are new, which is rare.
pub(crate) fn upload_looks(
    looks: Res<LookValues>,
    assets: Res<DrawAssets>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    let held = buffers
        .get(&assets.looks)
        .and_then(|buffer| buffer.cast_slice::<Values>().map(<[Values]>::len))
        .unwrap_or(0);
    let Some(new) = looks.values().get(held..).filter(|new| !new.is_empty()) else {
        return;
    };
    if let Some(mut buffer) = buffers.get_mut(&assets.looks) {
        buffer.extend_from_slice(new);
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
