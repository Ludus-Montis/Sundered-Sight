//! The probe (Decisions 0130-1, 0130-3): while E is held, a label beside the mouse cursor says
//! what the character holds of the patch it points at, read from the beliefs the client has
//! been sent. It aims at the drawn terrain, the believed world, and gathers no evidence.

use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    axes::world_position,
    draw::TerrainSurface,
    patches::{Patches, patch_reading},
};

/// Where the label sits from the cursor, in pixels.
const BESIDE_CURSOR: f32 = 16.0;

/// Sets up the probe's label; [`probe`] shows it.
pub(crate) struct ProbePlugin;

impl Plugin for ProbePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup);
    }
}

/// Marks the probe's label.
#[derive(Component)]
pub(crate) struct ProbeLabel;

fn setup(mut commands: Commands) {
    commands.spawn((
        ProbeLabel,
        Text::new(""),
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
        Visibility::Hidden,
    ));
}

/// What the probe aims through: the window's cursor and the camera's view of the terrain.
type Aim<'w, 's> = (
    Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<Camera3d>>,
    Query<'w, 's, (), With<TerrainSurface>>,
    MeshRayCast<'w, 's>,
);

// Every frame: while E is held, the label beside the cursor reads the patch held nearest the
// terrain under it: how it felt, "not touched" if none is near, or "nothing there" off the
// terrain. Hidden otherwise.
pub(crate) fn probe(
    keys: Res<ButtonInput<KeyCode>>,
    patches: Res<Patches>,
    (windows, cameras, surfaces, mut ray_cast): Aim,
    mut labels: Query<(&mut Text, &mut Node, &mut Visibility), With<ProbeLabel>>,
) {
    let Ok((mut text, mut node, mut visibility)) = labels.single_mut() else {
        return;
    };
    let cursor = windows.single().ok().and_then(Window::cursor_position);
    let Some(cursor) = cursor.filter(|_| keys.pressed(KeyCode::KeyE)) else {
        *visibility = Visibility::Hidden;
        return;
    };
    let aimed = cameras.single().ok().and_then(|(camera, eye)| {
        let ray = camera.viewport_to_world(eye, cursor).ok()?;
        let on_terrain = |entity| surfaces.contains(entity);
        let settings = MeshRayCastSettings::default().with_filter(&on_terrain);
        let (_, hit) = ray_cast.cast_ray(ray, &settings).first()?;
        world_position(hit.point)
    });
    let reading = aimed.map_or("nothing there", |at| {
        patches.nearest(at).map_or("not touched", patch_reading)
    });
    if text.0 != reading {
        reading.clone_into(&mut text.0);
    }
    node.left = Val::Px(cursor.x + BESIDE_CURSOR);
    node.top = Val::Px(cursor.y + BESIDE_CURSOR);
    *visibility = Visibility::Visible;
}
