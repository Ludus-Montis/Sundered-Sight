//! The cue for a patch that stood out when it was made out (Decision 0130-3): a small glow
//! where it was, fading over a second. It can be missed, as a creak underfoot can; the probe
//! reads the patch back.

use bevy::{
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
};
use quantities::spatial::WorldPosition;

use crate::axes::bevy_position;

/// How long a cue shows, in seconds.
const CUE_SECONDS: f32 = 1.0;
/// How big it is: a sphere this many metres round.
const CUE_RADIUS: f32 = 0.12;
/// Its colour, warm and bright against stone and earth.
const CUE_COLOUR: Color = Color::srgb(1.0, 0.85, 0.45);

/// Sets up what cues are drawn with; [`fade`] fades them.
pub(crate) struct CuePlugin;

impl Plugin for CuePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup);
    }
}

/// The sphere every cue is drawn with, made once.
#[derive(Resource)]
pub(crate) struct CueMesh(Handle<Mesh>);

/// A cue showing, and how long it has left.
#[derive(Component)]
pub(crate) struct Cue {
    left: f32,
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    commands.insert_resource(CueMesh(meshes.add(Sphere::new(CUE_RADIUS))));
}

/// Shows a cue at `at`. It has its own material, so it fades on its own, and removes itself
/// when done: nothing else keeps it.
///
/// Cost: one material asset per cue, only when a patch stands out: a few a minute.
pub(crate) fn show(
    commands: &mut Commands,
    mesh: &CueMesh,
    materials: &mut Assets<StandardMaterial>,
    at: WorldPosition,
) {
    let material = materials.add(StandardMaterial {
        base_color: CUE_COLOUR,
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    // The point lies just inside the solid met, so the sphere is half buried, often under the
    // character: it casts no shadow, which showed as a black disc on the floor (spec 0130,
    // 3b.3a), and takes none, so it glows alike everywhere.
    commands.spawn((
        Cue { left: CUE_SECONDS },
        Mesh3d(mesh.0.clone()),
        MeshMaterial3d(material),
        Transform::from_translation(bevy_position(at)),
        NotShadowCaster,
        NotShadowReceiver,
    ));
}

// Every frame: each cue fades by the frame's time, and is removed once it has faded out; its
// material goes with its last handle.
pub(crate) fn fade(
    mut commands: Commands,
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cues: Query<(Entity, &mut Cue, &MeshMaterial3d<StandardMaterial>)>,
) {
    for (entity, mut cue, material) in &mut cues {
        cue.left -= time.delta_secs();
        if cue.left <= 0.0 {
            commands.entity(entity).despawn();
        } else if let Some(mut shown) = materials.get_mut(&material.0) {
            shown.base_color = CUE_COLOUR.with_alpha(cue.left / CUE_SECONDS);
        }
    }
}
