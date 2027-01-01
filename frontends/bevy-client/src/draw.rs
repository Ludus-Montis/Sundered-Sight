//! What the client draws: each belief the session's updates tell it of, by belief id, and
//! nothing else (Decision 0095-3). A place is its region's mesh (Decision 0117-2), the
//! character's own body its figure, posed as the session says (spec 0184, 4.2), and any other
//! presence a 3D marker, lit by one directional light.

use std::collections::BTreeMap;

use api::Update;
use bevy::{prelude::*, render::storage::ShaderBuffer};
use form::{BodyShape, PlaceForm, Pose};
use std::sync::Arc;
use view::{Belief, BeliefContent, BeliefId, BeliefLocation};

use crate::{
    axes::bevy_position,
    cue::{self, CueMesh},
    development_line::DevelopmentLine,
    figure::{self, Eyes, Figure, FigurePiece},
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
            .init_resource::<Posed>()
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

/// Marks the character's figure, which the camera follows. Its transform is at the feet.
#[derive(Component)]
pub(crate) struct Character;

/// Marks what is drawn for a presence, standing at its feet: what a change moves.
#[derive(Component)]
pub(crate) struct Standing;

/// The latest pose each figure was sent and hasn't yet been placed by (spec 0184, 4.2 R25):
/// `draw` holds it, and `pose_figures` places the figure by it once it is drawn.
#[derive(Resource, Default)]
pub(crate) struct Posed(BTreeMap<BeliefId, Pose>);

/// What the terrain and the marker are drawn with, made once.
#[derive(Resource)]
pub(crate) struct DrawAssets {
    terrain: Handle<SurfaceMaterial>,
    /// Every look's values, as the terrain's material reads them (Decision 0169-7).
    looks: Handle<ShaderBuffer>,
    marker: Handle<Mesh>,
    marker_material: Handle<StandardMaterial>,
    /// What the character's figure is drawn with (spec 0184, 4.2).
    figure_material: Handle<StandardMaterial>,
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
        figure_material: materials.add(Color::srgb(0.8, 0.62, 0.5)),
    });
}

/// What `draw` keeps up to date besides what it draws: the readings the probe reads, and what
/// a cue is drawn with.
/// What `draw` moves or rewrites in place: what stands for each presence, the development line,
/// and the poses it holds for the figures.
type Shown<'w, 's> = (
    Query<'w, 's, &'static mut Transform, With<Standing>>,
    Query<'w, 's, &'static mut Text, With<DevelopmentLine>>,
    ResMut<'w, Posed>,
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
    (mut markers, mut development, mut posed): Shown,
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
            Update::Remove(id) => {
                posed.0.remove(&id);
                despawn_all(&mut commands, drawn.0.remove(&id));
            }
            Update::Development(line) => {
                for mut text in &mut development {
                    text.0.clone_from(&line);
                }
            }
            Update::Pose { id, pose } => {
                posed.0.insert(id, pose);
            }
        }
    }
}

/// Draws `belief`: the character's own body as its figure and any other presence as its marker,
/// each standing at its feet, and a place as its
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
        BeliefContent::Presence {
            location,
            own_body: Some(shape),
            ..
        } => vec![spawn_figure(
            commands,
            (assets, meshes),
            (belief.id, shape),
            feet(*location),
        )],
        BeliefContent::Presence { location, .. } => {
            let marker = commands
                .spawn((
                    Standing,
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

/// Spawns the character's figure for belief `id`, of `shape`, standing at `feet`: one mesh per
/// part and element, placed once its first pose comes (`pose_figures`).
///
/// Cost: one mesh asset per piece, a few dozen, once, when the character is first drawn.
fn spawn_figure(
    commands: &mut Commands,
    (assets, meshes): (&DrawAssets, &mut Assets<Mesh>),
    (id, shape): (BeliefId, &Arc<BodyShape>),
    feet: Vec3,
) -> Entity {
    let rest = Pose::new(
        form::Placement {
            at: quantities::spatial::WorldDisplacement::ZERO,
            turn: quantities::spatial::Rotation::IDENTITY,
        },
        vec![quantities::spatial::Rotation::IDENTITY; shape.parts().len().saturating_sub(1)],
    );
    let mut pieces = Vec::new();
    let root = commands
        .spawn((
            Character,
            Standing,
            Eyes::default(),
            Transform::from_translation(feet),
            Visibility::default(),
        ))
        .with_children(|parent| {
            for piece in figure::pieces(figure::origin(), shape, &rest) {
                let entity = parent
                    .spawn((
                        FigurePiece,
                        Pingable(Pinged::Creature),
                        PresenceOf(id),
                        Mesh3d(meshes.add(piece.mesh())),
                        MeshMaterial3d(assets.figure_material.clone()),
                        piece.transform(),
                    ))
                    .id();
                pieces.push(entity);
            }
        })
        .id();
    commands.entity(root).insert(Figure {
        shape: Arc::clone(shape),
        pieces,
    });
    root
}

/// Every frame, after `draw`: places each figure by the pose it was last sent, one piece a part
/// and element, and its eyes for first person. A figure sent nothing new stays as it is.
///
/// Cost: a figure's pieces placed, linear in its parts, only on a frame a pose came; the pose
/// is taken, not copied.
pub(crate) fn pose_figures(
    drawn: Res<Drawn>,
    mut posed: ResMut<Posed>,
    mut figures: Query<(&Figure, &mut Eyes)>,
    mut pieces: Query<&mut Transform, With<FigurePiece>>,
) {
    let waiting: Vec<BeliefId> = posed.0.keys().copied().collect();
    for id in waiting {
        let Some(root) = drawn
            .0
            .get(&id)
            .and_then(|entities| entities.first().copied())
        else {
            continue;
        };
        let Ok((figure, mut eyes)) = figures.get_mut(root) else {
            continue;
        };
        let Some(pose) = posed.0.remove(&id) else {
            continue;
        };
        let placed = figure::pieces(figure::origin(), &figure.shape, &pose);
        for (entity, piece) in figure.pieces.iter().zip(placed) {
            if let Ok(mut transform) = pieces.get_mut(*entity) {
                *transform = piece.transform();
            }
        }
        eyes.0 = figure::eyes(figure::origin(), &figure.shape, &pose);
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
