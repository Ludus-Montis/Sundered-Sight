//! Where a body standing somewhere meets solid terrain (Decision 0130-3): the ground underfoot,
//! and the first solid point its side would overlap.

use super::{BodyExtent, Contact, Terrain};
use crate::spatial::{Direction, WorldDisplacement, WorldDistance, WorldPosition};

/// How far below the feet the ground underfoot is met.
const BELOW_FEET: f64 = 0.05;
/// How far above its feet a body in the air meets solid: clear of a floor it is just above,
/// and well under any step.
const AIR_CLEARANCE: f64 = 0.01;

/// The cosine of a sixteenth of a turn (22.5 degrees).
const NEAR: f64 = 0.923_879_532_511_286_7;
/// Its sine.
const FAR: f64 = 0.382_683_432_365_089_8;
/// The cosine and sine of an eighth of a turn.
const HALF: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// How long the sum of the solid points' directions must be to say which way the solid lies;
/// shorter, they cancelled out.
const CANCELLED: f64 = 1e-9;

/// Sixteen directions round the body, a sixteenth of a turn apart, as unit x and y: a fixed
/// table rather than trigonometry at run time, so every platform probes the same points.
const AROUND: [(f64, f64); 16] = [
    (1.0, 0.0),
    (NEAR, FAR),
    (HALF, HALF),
    (FAR, NEAR),
    (0.0, 1.0),
    (-FAR, NEAR),
    (-HALF, HALF),
    (-NEAR, FAR),
    (-1.0, 0.0),
    (-NEAR, -FAR),
    (-HALF, -HALF),
    (-FAR, -NEAR),
    (0.0, -1.0),
    (FAR, -NEAR),
    (HALF, -HALF),
    (NEAR, -FAR),
];

/// The solid just below `feet`, if there is any.
pub(super) fn underfoot(terrain: &Terrain, feet: WorldPosition) -> Option<Contact> {
    let depth = WorldDistance::from_metres(BELOW_FEET).ok()?;
    let at = WorldPosition::new(feet.x, feet.y, feet.z.lower_by(depth).ok()?);
    terrain.sample(at).map(|material| Contact { at, material })
}

/// What a body's side meets: the solid point it presses, and which way the solid lies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Pressing {
    /// The solid point most ahead along the heading (Decision 0130-3).
    pub(super) contact: Contact,
    /// The way into the solid, horizontal: the sum of the directions of every solid point
    /// round the edge at that level, so a flat wall gives its normal however the sixteen
    /// points fall against it. `None` if they cancel out, as when solid lies all round.
    pub(super) into: Option<Direction>,
}

/// What the side of a body with `extent`, standing at `feet`, meets: round its edge, from its
/// step height up to its head, the lowest level that meets any solid, and at that level the
/// point most ahead along `heading`. `None` if its side is clear. Solid below the step height
/// is a step its feet take, not a wall.
///
/// Cost: 16 terrain samples a level, a level every grid spacing from step height to head:
/// for the character, about 100 samples per move, a constant; no allocation.
pub(super) fn pressed_against(
    terrain: &Terrain,
    feet: WorldPosition,
    extent: BodyExtent,
    heading: Direction,
) -> Option<Pressing> {
    pressed_from(terrain, feet, extent, heading, extent.step_height.metres())
}

/// As [`pressed_against`], for a body in the air: its feet take no steps there, so its side
/// meets solid from just above its feet (found in play, 2027-01-01: a body falling past a
/// step's face sank into it).
///
/// Cost: as `pressed_against`, a few more levels: about 130 samples for the character.
pub(super) fn pressed_in_air(
    terrain: &Terrain,
    feet: WorldPosition,
    extent: BodyExtent,
    heading: Direction,
) -> Option<Pressing> {
    pressed_from(terrain, feet, extent, heading, AIR_CLEARANCE)
}

/// What the side of a body meets, from `low` above its feet up to its head.
fn pressed_from(
    terrain: &Terrain,
    feet: WorldPosition,
    extent: BodyExtent,
    heading: Direction,
    low: f64,
) -> Option<Pressing> {
    let spacing = terrain.spacing().metres();
    let high = extent.height.metres();
    let mut levels = (0_u32..)
        .map(|level| low + f64::from(level) * spacing)
        .take_while(|&up| up < high)
        .chain(std::iter::once(high));
    levels.find_map(|up| pressing_at(terrain, feet, (extent.radius.metres(), up), heading))
}

/// What the points round the body's edge, `radius` out and `up` above `feet`, meet: the
/// solid one most ahead along `heading`, and the way into the solid; `None` if none is solid.
fn pressing_at(
    terrain: &Terrain,
    feet: WorldPosition,
    (radius, up): (f64, f64),
    heading: Direction,
) -> Option<Pressing> {
    let mut most_ahead: Option<(f64, Contact)> = None;
    let (mut into_x, mut into_y) = (0.0, 0.0);
    for &(x, y) in &AROUND {
        let Some(contact) = solid_at(terrain, feet, (x * radius, y * radius, up)) else {
            continue;
        };
        (into_x, into_y) = (into_x + x, into_y + y);
        let ahead = x * heading.x() + y * heading.y();
        // The last of equals, as `max_by` gave before the way in was summed alongside.
        if most_ahead.is_none_or(|(best, _)| ahead >= best) {
            most_ahead = Some((ahead, contact));
        }
    }
    // Directions that cancel leave only rounding, about 1e-16: no way at all.
    let into = (into_x.hypot(into_y) > CANCELLED)
        .then(|| Direction::from_components(into_x, into_y, 0.0).ok())
        .flatten();
    most_ahead.map(|(_, contact)| Pressing { contact, into })
}

/// The solid at `offset` metres from `feet`, as a contact, if it is solid.
fn solid_at(terrain: &Terrain, feet: WorldPosition, (x, y, z): (f64, f64, f64)) -> Option<Contact> {
    let at = feet
        .displaced_by(WorldDisplacement::from_metres(x, y, z).ok()?)
        .ok()?;
    terrain.sample(at).map(|material| Contact { at, material })
}

#[cfg(test)]
#[path = "body_contact.tests.rs"]
mod tests;
