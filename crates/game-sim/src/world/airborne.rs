//! Moving through the air (spec 0184, 4.1 point 1; #50): gravity on the vertical speed, the
//! horizontal speed carried on, walls still stopping the body sideways, a ceiling stopping a
//! rise, and landing checked along the tick's whole fall.

use super::{
    BodyExtent, Terrain,
    body_contact::{self, Pressing},
    legs, world_footing,
};
use crate::{
    motion::Velocity,
    spatial::{Direction, WorldCoordinate, WorldPosition},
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
        position: WorldPosition::new(across.x, across.y, z),
        velocity: Velocity::from_metres_per_second(velocity.x(), velocity.y(), vz)
            .unwrap_or(Velocity::ZERO),
        landed,
        pressed,
    }
}

/// Where a tick's horizontal travel takes the body, and the wall that stopped it, if one did:
/// a stopped body stays where it was across, its height unchanged.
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
    match body_contact::pressed_against(terrain, ahead, extent, heading) {
        Some(pressing) => (from, Some(pressing)),
        None => (ahead, None),
    }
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
