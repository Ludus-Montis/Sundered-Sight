//! The probe (Decisions 0130-1, 0130-3): pressing Q pings whatever belief is drawn under the
//! mouse cursor, a surface or a creature, and a label pinned to the point pinged says what the
//! character holds of it, fading over two seconds; an untouched surface, what was made out of
//! the face struck. It is read from the beliefs the client has
//! been sent, aimed at what the client drew, the believed world, and gathers no evidence.

use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    axes::world_position,
    draw::{Pingable, PresenceOf},
    known::{Known, reading},
    looks::Looks,
};

/// How long a ping's label shows, in seconds.
const PING_SECONDS: f32 = 2.0;
/// Where the label sits from the point pinged, on screen, in pixels.
const BESIDE_POINT: f32 = 12.0;

/// Sets up the probe's label; [`probe`] pings and shows it.
pub(crate) struct ProbePlugin;

impl Plugin for ProbePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup);
    }
}

/// The probe's label: where the last ping struck, in Bevy's space, and how long it has left.
#[derive(Component)]
pub(crate) struct ProbeLabel {
    at: Vec3,
    left: f32,
}

fn setup(mut commands: Commands) {
    commands.spawn((
        ProbeLabel {
            at: Vec3::ZERO,
            left: 0.0,
        },
        Text::new(""),
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
        Visibility::Hidden,
    ));
}

/// What a ping aims through: the window's cursor, the camera, and what was drawn for beliefs.
type Aim<'w, 's> = (
    Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<Camera3d>>,
    Query<
        'w,
        's,
        (
            &'static Pingable,
            Option<&'static Looks>,
            Option<&'static PresenceOf>,
        ),
    >,
    MeshRayCast<'w, 's>,
);

/// The probe's label, as it is drawn.
type Label<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut ProbeLabel,
        &'static mut Text,
        &'static mut TextColor,
        &'static mut Node,
        &'static mut Visibility,
    ),
>;

// Every frame: a press of Q pings under the cursor and the label takes the reading; then the
// label, while it lasts, is placed beside the point pinged and fades. Hidden once faded, or
// while the point is out of view.
pub(crate) fn probe(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    known: Res<Known>,
    (windows, cameras, pingable, mut ray_cast): Aim,
    mut labels: Label,
) {
    let Ok((mut label, mut text, mut colour, mut node, mut visibility)) = labels.single_mut()
    else {
        return;
    };
    let Ok((camera, eye)) = cameras.single() else {
        return;
    };
    if keys.just_pressed(KeyCode::KeyQ) {
        let cursor = windows.single().ok().and_then(Window::cursor_position);
        let hit = cursor.and_then(|cursor| {
            let ray = camera.viewport_to_world(eye, cursor).ok()?;
            let drawn = |entity| pingable.contains(entity);
            let settings = MeshRayCastSettings::default().with_filter(&drawn);
            let (entity, hit) = ray_cast.cast_ray(ray, &settings).first()?;
            let (pinged, looks, presence) = pingable.get(*entity).ok()?;
            // What was made out where it struck: the hit triangle's entry, for a surface; what
            // was made out of it, for a creature.
            let look = match (looks.zip(hit.triangle_index), presence) {
                (Some((looks, triangle)), _) => looks.at(triangle),
                (None, Some(presence)) => known.presence_look(presence.0),
                (None, None) => &[][..],
            };
            Some((pinged.0, hit.point, look))
        });
        if let Some((pinged, point, look)) = hit {
            text.0 = world_position(point).map_or_else(
                || "nothing there".to_owned(),
                |at| reading(pinged, at, &known, look),
            );
            *label = ProbeLabel {
                at: point,
                left: PING_SECONDS,
            };
        }
    }
    label.left = (label.left - time.delta_secs()).max(0.0);
    let on_screen = camera.world_to_viewport(eye, label.at).ok();
    let Some(spot) = on_screen.filter(|_| label.left > 0.0) else {
        *visibility = Visibility::Hidden;
        return;
    };
    node.left = Val::Px(spot.x + BESIDE_POINT);
    node.top = Val::Px(spot.y - BESIDE_POINT);
    colour.0 = Color::WHITE.with_alpha(label.left / PING_SECONDS);
    *visibility = Visibility::Visible;
}
