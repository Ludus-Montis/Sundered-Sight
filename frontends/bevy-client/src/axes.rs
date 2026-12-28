//! The world's axes in Bevy's: the world is Z up, Bevy Y up.

use bevy::math::Vec3;
use quantities::spatial::WorldPosition;

/// The world's (x, y, z), Z up, in Bevy's axes, Y up: (x, z, -y). A rotation, so a face's
/// winding, and which side is its front, are kept.
pub(crate) fn bevy_axes([x, y, z]: [f32; 3]) -> [f32; 3] {
    [x, z, -y]
}

/// Where a world position is in Bevy's space, in metres: `f32`, as Bevy draws.
pub(crate) fn bevy_position(at: WorldPosition) -> Vec3 {
    let metres = |c: f64| c as f32;
    Vec3::from(bevy_axes([
        metres(at.x.metres()),
        metres(at.y.metres()),
        metres(at.z.metres()),
    ]))
}

#[cfg(test)]
#[path = "axes.tests.rs"]
mod tests;
