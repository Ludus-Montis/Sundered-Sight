//! Moving through the air (spec 0184, 4.1 point 1; #50): gravity on the vertical speed, the
//! horizontal speed carried on, walls still stopping the body sideways, a ceiling stopping a
//! rise, and landing checked along the tick's whole fall.

use super::{
    BodyExtent, Terrain,
    body_contact::{self, Pressing},
    legs, movement, world_footing,
};
use crate::{
    motion::Velocity,
    spatial::{Direction, WorldCoordinate, WorldDisplacement, WorldDistance, WorldPosition},
};

/// The pull of gravity, downward, in metres per second squared: the one place it is named.
pub const GRAVITY: f64 = 9.81;

/// What one tick in the air comes to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct AirStride {
    /// Where its feet are after the tick.
    pub(super) position: WorldPosition,
    /// Its velocity after the tick: gravity's, less what a wall, a ceiling or the ground took.
    pub(super) velocity: Velocity,
    /// Whether it landed on the ground.
    pub(super) landed: bool,
    /// What its side pressed against, if a wall stopped it.
    pub(super) pressed: Option<Pressing>,
}

/// One tick in the air for a body with `extent` at `from`, moving at `velocity`: across first,
/// stopped by walls, then up or down, exactly as constant gravity moves it over the tick.
pub(super) fn air_stride(
    terrain: &Terrain,
    from: WorldPosition,
    extent: BodyExtent,
    velocity: Velocity,
) -> AirStride {
    let (across, pressed) = sideways(terrain, from, extent, velocity);
    let velocity = legs::off_the_wall(velocity, pressed.and_then(|p| p.into));
    let t = legs::tick_seconds();
    let drop = velocity.z() * t - 0.5 * GRAVITY * t * t;
    let falling = velocity.z() - GRAVITY * t;
    let (z, vz, landed) = vertical(terrain, across, extent, (drop, falling));
    AirStride {
        position: clear_of(terrain, WorldPosition::new(across.x, across.y, z), extent),
        velocity: Velocity::from_metres_per_second(velocity.x(), velocity.y(), vz)
            .unwrap_or(Velocity::ZERO),
        landed,
        pressed,
    }
}

/// Where a tick's horizontal travel takes the body, and the wall it met, if it met one: its
/// whole side collides, feet to head, and a body meeting a wall slides along it as on the
/// ground, or stays where it was across if nothing is left of the move; its height unchanged.
fn sideways(
    terrain: &Terrain,
    from: WorldPosition,
    extent: BodyExtent,
    velocity: Velocity,
) -> (WorldPosition, Option<Pressing>) {
    let step = velocity.horizontal().displacement_in(legs::one_tick());
    let Ok(heading) = Direction::from_components(step.x_metres(), step.y_metres(), 0.0) else {
        return (from, None);
    };
    let Ok(ahead) = from.displaced_by(step) else {
        return (from, None);
    };
    match body_contact::blocking_in_air(terrain, ahead, extent, heading) {
        Some(pressing) => {
            let slid = slid(
                terrain,
                from,
                extent,
                (heading, step.x_metres().hypot(step.y_metres())),
                pressing,
            );
            (slid.unwrap_or(from), Some(pressing))
        }
        None => (ahead, None),
    }
}

/// Where the body goes sliding along what `pressing` met: its heading with the part into the
/// solid taken out, at the share of its travel that part leaves. `None` if nothing is left of
/// it, or the slide meets solid too.
fn slid(
    terrain: &Terrain,
    from: WorldPosition,
    extent: BodyExtent,
    (heading, travel): (Direction, f64),
    pressing: Pressing,
) -> Option<WorldPosition> {
    let (along, share) = movement::along_wall(heading, pressing.into?)?;
    let distance = WorldDistance::from_metres(travel * share).ok()?;
    let ahead = from
        .displaced_by(WorldDisplacement::along(along, distance))
        .ok()?;
    body_contact::blocking_in_air(terrain, ahead, extent, along)
        .is_none()
        .then_some(ahead)
}

/// The height after a tick's `drop` (negative falls), the vertical speed after it, and whether
/// it landed: a fall stops on the highest surface it passes; a rise stops under a ceiling.
fn vertical(
    terrain: &Terrain,
    feet: WorldPosition,
    extent: BodyExtent,
    (drop, falling): (f64, f64),
) -> (WorldCoordinate, f64, bool) {
    let from = feet.z.metres();
    let to = from + drop;
    if drop < 0.0 {
        if let Some(top) = world_footing::landing(terrain, feet, (to, from)) {
            return (top, 0.0, true);
        }
    } else if !headroom(terrain, feet, extent, drop) {
        return (feet.z, 0.0, false);
    }
    match WorldCoordinate::from_metres(to) {
        Ok(z) => (z, falling, false),
        Err(_) => (feet.z, 0.0, false),
    }
}

/// Whether the body's column is open above its head for a rise of `by` metres.
fn headroom(terrain: &Terrain, feet: WorldPosition, extent: BodyExtent, by: f64) -> bool {
    let head = feet.z.metres() + extent.height.metres();
    let (Ok(from), Ok(to)) = (
        WorldCoordinate::from_metres(head),
        WorldCoordinate::from_metres(head + by),
    ) else {
        return false;
    };
    terrain.column(feet.x, feet.y).is_clear(from, to)
}

/// Steps a body in the air tries, at most, to push it clear of solid it dropped into.
const CLEARING_STEPS: u32 = 8;

/// `feet`, or, if a body there overlaps solid at its side, as it does dropping past the edge it
/// walked off, the nearest of a few steps away from that solid, up to its radius, where it is
/// clear: it slides off the edge rather than sinking into its side (found in play, 2027-01-01).
/// Where no step clears it, `feet`.
///
/// Cost: one overlap probe, about 130 samples; only while overlapping, up to `CLEARING_STEPS`
/// more; no allocation.
fn clear_of(terrain: &Terrain, feet: WorldPosition, extent: BodyExtent) -> WorldPosition {
    let Some(out) = body_contact::way_out_in_air(terrain, feet, extent) else {
        return feet;
    };
    let step = extent.radius.metres() / f64::from(CLEARING_STEPS);
    (1..=CLEARING_STEPS)
        .filter_map(|k| {
            let by = step * f64::from(k);
            let away = WorldDisplacement::from_metres(out.x() * by, out.y() * by, 0.0).ok()?;
            feet.displaced_by(away).ok()
        })
        .find(|&moved| body_contact::clear_in_air(terrain, moved, extent))
        .unwrap_or(feet)
}

#[cfg(test)]
#[path = "airborne.tests.rs"]
mod tests;
