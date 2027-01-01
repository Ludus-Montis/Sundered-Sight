// THROWAWAY until #116: the camera designed properly replaces this simple orbit.
//! The third-person camera that orbits the character (spec 0006, 3a.6 settled point 2):
//! right-drag orbits it, the scroll wheel zooms, and V looks from the character's eyes. The
//! keys walk the way it faces. Kept to these controls on purpose (#116).

use std::f32::consts::FRAC_PI_2;

use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit},
    prelude::*,
};
use quantities::spatial::Direction;

use crate::{draw::Character, figure::Eyes};

/// How far a pixel of drag turns the camera.
pub(crate) const DRAG_RADIANS_PER_PIXEL: f32 = 0.008;
/// How near and far it may be from the character, in metres.
pub(crate) const MIN_DISTANCE: f32 = 2.0;
pub(crate) const MAX_DISTANCE: f32 = 25.0;
/// How far above level it looks down at the character: never level, never overhead.
const MIN_PITCH: f32 = 0.08;
const MAX_PITCH: f32 = 1.4;
/// Where it starts: steep enough to see over the room's 2 m south wall, 8 m away.
const START_PITCH: f32 = 0.95;
const START_DISTANCE: f32 = 8.0;
/// Its eyes in first person when the figure gives none, and the point it aims at in third,
/// above the feet (metres).
const EYE_HEIGHT: f32 = 1.7;
const AIM_HEIGHT: f32 = 1.0;
/// How much a line of scroll zooms, as a fraction of the distance.
const ZOOM_PER_LINE: f32 = 0.1;
/// Pixels of a high-resolution scroll to a line.
const PIXELS_PER_LINE: f32 = 40.0;
/// How far up or down it may look in first person, and where it starts.
const MAX_LOOK: f32 = 1.2;
const START_LOOK: f32 = -0.15;

/// Where the camera is, relative to the character: which way it faces, how far above level
/// it looks down, how far away it is, and whether it looks from the character's eyes.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub(crate) struct OrbitCamera {
    /// The way it faces, in the world's ground plane: radians from east, toward north.
    yaw: f32,
    pitch: f32,
    distance: f32,
    first_person: bool,
    /// In first person, how far above level it looks.
    look: f32,
}

impl Default for OrbitCamera {
    /// South of the character, looking north, so W walks north at the start as spec 0004's
    /// room scenario assumes.
    fn default() -> Self {
        Self {
            yaw: FRAC_PI_2,
            pitch: START_PITCH,
            distance: START_DISTANCE,
            first_person: false,
            look: START_LOOK,
        }
    }
}

impl OrbitCamera {
    /// The way it faces across the ground, for the keys to walk.
    pub(crate) fn facing(&self) -> Direction {
        let (north, east) = self.yaw.sin_cos();
        Direction::from_components(f64::from(east), f64::from(north), 0.0)
            .unwrap_or_else(|_| Self::default().facing())
    }

    /// Whether it looks from the character's eyes.
    pub(crate) fn is_first_person(&self) -> bool {
        self.first_person
    }

    /// Turned by a drag of `by` pixels: across turns it around the character, up and down
    /// tilts it, within its limits.
    pub(crate) fn dragged(&mut self, by: Vec2) {
        self.yaw -= by.x * DRAG_RADIANS_PER_PIXEL;
        let tilt = by.y * DRAG_RADIANS_PER_PIXEL;
        if self.first_person {
            self.look = (self.look - tilt).clamp(-MAX_LOOK, MAX_LOOK);
        } else {
            self.pitch = (self.pitch + tilt).clamp(MIN_PITCH, MAX_PITCH);
        }
    }

    /// Zoomed by `lines` of scroll: forward brings it in, back takes it out, within limits.
    pub(crate) fn scrolled(&mut self, lines: f32) {
        let zoomed = self.distance * (-lines * ZOOM_PER_LINE).exp();
        self.distance = zoomed.clamp(MIN_DISTANCE, MAX_DISTANCE);
    }

    /// From the character's eyes, or back to orbiting it.
    pub(crate) fn toggle_view(&mut self) {
        self.first_person = !self.first_person;
    }

    /// Where it is and the point it looks at, in Bevy's axes, for a character whose feet are
    /// at `feet` and whose eyes, if its figure gives them, are `eyes` from its feet: first
    /// person sits there (spec 0184, 4.2 R26).
    pub(crate) fn eye_and_aim(&self, feet: Vec3, eyes: Option<Vec3>) -> (Vec3, Vec3) {
        // Facing (cos yaw, sin yaw) across the world's ground is (cos yaw, 0, -sin yaw) in
        // Bevy's axes (Y up, world y along -z).
        let forward = Vec3::new(self.yaw.cos(), 0.0, -self.yaw.sin());
        if self.first_person {
            let eye = feet + eyes.unwrap_or(Vec3::Y * EYE_HEIGHT);
            let ahead = forward * self.look.cos() + Vec3::Y * self.look.sin();
            (eye, eye + ahead)
        } else {
            let aim = feet + Vec3::Y * AIM_HEIGHT;
            let back = forward * (self.distance * self.pitch.cos());
            let up = Vec3::Y * (self.distance * self.pitch.sin());
            (aim - back + up, aim)
        }
    }
}

/// Every frame: V toggles the view, a right-drag turns the camera, and the wheel zooms it.
pub(crate) fn steer(
    mut camera: ResMut<OrbitCamera>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
) {
    if keys.just_pressed(KeyCode::KeyV) {
        camera.toggle_view();
    }
    if buttons.pressed(MouseButton::Right) {
        camera.dragged(motion.delta);
    }
    let lines = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / PIXELS_PER_LINE,
    };
    if lines != 0.0 {
        camera.scrolled(lines);
    }
}

/// The character's figure, where it stands, whether it shows and where its eyes are, never the
/// camera.
type Marker<'w, 's> = Query<
    'w,
    's,
    (
        &'static Transform,
        &'static mut Visibility,
        Option<&'static Eyes>,
    ),
    (With<Character>, Without<Camera3d>),
>;

/// Every frame, after drawing: places the camera for the character's figure, at its eyes in
/// first person, and hides the figure then.
pub(crate) fn follow(
    camera: Res<OrbitCamera>,
    mut characters: Marker,
    mut eyes: Query<&mut Transform, With<Camera3d>>,
) {
    let Some((feet, mut visibility, seeing)) = characters.iter_mut().next() else {
        return;
    };
    *visibility = if camera.is_first_person() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    let (eye, aim) = camera.eye_and_aim(feet.translation, seeing.and_then(|seeing| seeing.0));
    for mut transform in &mut eyes {
        *transform = Transform::from_translation(eye).looking_at(aim, Vec3::Y);
    }
}

#[cfg(test)]
#[path = "camera.tests.rs"]
mod tests;
