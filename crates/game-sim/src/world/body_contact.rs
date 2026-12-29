//! Where a body standing somewhere meets solid terrain (Decision 0130-3): the ground underfoot,
//! and the first solid point its side would overlap.

use super::{BodyExtent, Contact, Terrain};
use crate::spatial::{Direction, WorldDisplacement, WorldDistance, WorldPosition};

/// How far below the feet the ground underfoot is felt.
const BELOW_FEET: f64 = 0.05;

/// The cosine of a sixteenth of a turn (22.5 degrees).
const NEAR: f64 = 0.923_879_532_511_286_7;
/// Its sine.
const FAR: f64 = 0.382_683_432_365_089_8;
/// The cosine and sine of an eighth of a turn.
const HALF: f64 = std::f64::consts::FRAC_1_SQRT_2;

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

/// The first solid point the side of a body with `extent`, standing at `feet`, overlaps:
/// round its edge, from its step height up to its head, the lowest level that meets any, and
/// at that level the point most ahead along `heading`. `None` if its side is clear.
///
/// Cost: 16 terrain samples a level, a level every grid spacing from step height to head:
/// for the character, about 100 samples per move, a constant; no allocation.
pub(super) fn pressed_against(
    terrain: &Terrain,
    feet: WorldPosition,
    extent: BodyExtent,
    heading: Direction,
) -> Option<Contact> {
    let spacing = terrain.spacing().metres();
    let (low, high) = (extent.step_height.metres(), extent.height.metres());
    let mut levels = (0_u32..)
        .map(|level| low + f64::from(level) * spacing)
        .take_while(|&up| up < high)
        .chain(std::iter::once(high));
    levels.find_map(|up| most_ahead_at(terrain, feet, (extent.radius.metres(), up), heading))
}

/// Of the points round the body's edge, `radius` out and `up` above `feet`, the solid one
/// most ahead along `heading`, if any is solid.
fn most_ahead_at(
    terrain: &Terrain,
    feet: WorldPosition,
    (radius, up): (f64, f64),
    heading: Direction,
) -> Option<Contact> {
    AROUND
        .iter()
        .filter_map(|&(x, y)| {
            let offset = WorldDisplacement::from_metres(x * radius, y * radius, up).ok()?;
            let at = feet.displaced_by(offset).ok()?;
            let material = terrain.sample(at)?;
            Some((x * heading.x() + y * heading.y(), Contact { at, material }))
        })
        .max_by(|(ahead, _), (other, _)| ahead.total_cmp(other))
        .map(|(_, contact)| contact)
}

#[cfg(test)]
#[path = "body_contact.tests.rs"]
mod tests;
