use quantities::spatial::SurfaceDistance;

use super::Point;
use crate::spatial::{WorldBounds, WorldCoordinate};

/// How far `point` is from the surface of `region`: negative inside (the distance to
/// the nearest face), zero on a face, positive outside (the distance to the nearest
/// face, edge or corner).
pub(super) fn box_signed_distance(point: Point, region: WorldBounds) -> SurfaceDistance {
    let qx = axis_distance(point.x, region.min().x, region.max().x);
    let qy = axis_distance(point.y, region.min().y, region.max().y);
    let qz = axis_distance(point.z, region.min().z, region.max().z);

    let clamp_out_x = clamp_to_zero(qx);
    let clamp_out_y = clamp_to_zero(qy);
    let clamp_out_z = clamp_to_zero(qz);
    let max_distance = qx.max(qy).max(qz);

    let outside =
        (clamp_out_x * clamp_out_x + clamp_out_y * clamp_out_y + clamp_out_z * clamp_out_z).sqrt();
    let inside = max_distance.min(0.0);

    SurfaceDistance::from_metres(outside + inside)
}

fn axis_distance(coordinate: f64, min: WorldCoordinate, max: WorldCoordinate) -> f64 {
    (min.metres() - coordinate).max(coordinate - max.metres())
}

fn clamp_to_zero(value: f64) -> f64 {
    value.max(0.0)
}

#[cfg(test)]
#[path = "box_distance.tests.rs"]
mod tests;
