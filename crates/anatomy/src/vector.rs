//! Plain three-vectors in metres or as directions, for the poser's arithmetic, and the turns
//! it builds from them. East, north, up, as the world's axes.

use quantities::spatial::{
    Angle, Direction, Rotation, WorldCoordinate, WorldDisplacement, WorldPosition,
};

/// East, north, up.
pub(crate) type Vector = [f64; 3];

/// Straight up.
pub(crate) const UP: Vector = [0.0, 0.0, 1.0];

pub(crate) fn add([ax, ay, az]: Vector, [bx, by, bz]: Vector) -> Vector {
    [ax + bx, ay + by, az + bz]
}

pub(crate) fn less([ax, ay, az]: Vector, [bx, by, bz]: Vector) -> Vector {
    [ax - bx, ay - by, az - bz]
}

pub(crate) fn scaled([x, y, z]: Vector, by: f64) -> Vector {
    [x * by, y * by, z * by]
}

pub(crate) fn dot([ax, ay, az]: Vector, [bx, by, bz]: Vector) -> f64 {
    ax * bx + ay * by + az * bz
}

pub(crate) fn cross([ax, ay, az]: Vector, [bx, by, bz]: Vector) -> Vector {
    [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]
}

pub(crate) fn length(v: Vector) -> f64 {
    dot(v, v).sqrt()
}

/// `v` made a unit long, if it has a length to speak of.
pub(crate) fn unit(v: Vector) -> Option<Vector> {
    let length = length(v);
    (length > 1e-12).then(|| scaled(v, 1.0 / length))
}

pub(crate) fn of(displacement: WorldDisplacement) -> Vector {
    [
        displacement.x_metres(),
        displacement.y_metres(),
        displacement.z_metres(),
    ]
}

pub(crate) fn displacement([x, y, z]: Vector) -> WorldDisplacement {
    WorldDisplacement::from_metres(x, y, z).unwrap_or(WorldDisplacement::ZERO)
}

/// A place in the world, for the arithmetic.
pub(crate) fn point(at: WorldPosition) -> Vector {
    [at.x.metres(), at.y.metres(), at.z.metres()]
}

/// The place `[x, y, z]` is, if it lies within the world.
pub(crate) fn position([x, y, z]: Vector) -> Option<WorldPosition> {
    let coordinate = |metres| WorldCoordinate::from_metres(metres).ok();
    Some(WorldPosition::new(
        coordinate(x)?,
        coordinate(y)?,
        coordinate(z)?,
    ))
}

/// `v` turned by `turn`.
pub(crate) fn turned(turn: Rotation, v: Vector) -> Vector {
    of(turn.apply(displacement(v)))
}

/// A turn of `radians` about `axis`; none if the axis has no length.
pub(crate) fn about([x, y, z]: Vector, radians: f64) -> Rotation {
    match (
        Direction::from_components(x, y, z),
        Angle::from_radians(radians),
    ) {
        (Ok(axis), Ok(angle)) => Rotation::about(axis, angle),
        _ => Rotation::IDENTITY,
    }
}

/// Facing `radians` east of north, from north: a turn about the upright.
pub(crate) fn heading(radians: f64) -> Rotation {
    about(UP, -radians)
}

/// How far east of north the horizontal `(east, north)` points, in radians.
pub(crate) fn bearing(east: f64, north: f64) -> f64 {
    libm::atan2(east, north)
}

/// The shortest turn that takes the way `from` points to the way `to` points.
pub(crate) fn between(from: Vector, to: Vector) -> Rotation {
    let (Some(from), Some(to)) = (unit(from), unit(to)) else {
        return Rotation::IDENTITY;
    };
    let axis = cross(from, to);
    let (sine, cosine) = (length(axis), dot(from, to));
    if sine > 1e-12 {
        return about(axis, libm::atan2(sine, cosine));
    }
    if cosine > 0.0 {
        return Rotation::IDENTITY;
    }
    let across = unit(cross(from, [1.0, 0.0, 0.0])).or_else(|| unit(cross(from, UP)));
    across.map_or(Rotation::IDENTITY, |axis| about(axis, std::f64::consts::PI))
}

/// Tilting the upright towards the horizontal `(east, north)`, by its length in radians.
pub(crate) fn tilt([east, north]: [f64; 2]) -> Rotation {
    let angle = east.hypot(north);
    about(cross(UP, [east, north, 0.0]), angle)
}

#[cfg(test)]
#[path = "vector.tests.rs"]
mod tests;
