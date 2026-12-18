#![expect(
    clippy::float_cmp,
    reason = "expected values are exactly representable"
)]

use super::{DistanceError, WorldDistance};
use crate::spatial::{WorldCoordinate, WorldPosition};

const LIMIT: f64 = WorldCoordinate::LIMIT_METRES;

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let coordinate = |m| WorldCoordinate::from_metres(m).expect("test value is a valid coordinate");
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

#[test]
fn rejects_the_smallest_negative_value() {
    assert_eq!(
        WorldDistance::from_metres(-5e-324),
        Err(DistanceError::Negative)
    );
}

#[test]
fn accepts_the_smallest_positive_value() {
    assert_eq!(
        WorldDistance::from_metres(5e-324).map(WorldDistance::metres),
        Ok(5e-324)
    );
}

#[test]
fn accepts_huge_finite_values() {
    // A distance has no world limit of its own: only coordinates do.
    assert_eq!(
        WorldDistance::from_metres(f64::MAX).map(WorldDistance::metres),
        Ok(f64::MAX)
    );
}

#[test]
fn negative_infinity_is_not_finite_rather_than_negative() {
    assert_eq!(
        WorldDistance::from_metres(f64::NEG_INFINITY),
        Err(DistanceError::NotFinite)
    );
}

#[test]
fn negative_zero_is_stored_with_the_bits_of_positive_zero() {
    let from_negative = WorldDistance::from_metres(-0.0).map(WorldDistance::metres);

    assert_eq!(from_negative.map(f64::to_bits), Ok(0.0_f64.to_bits()));
}

#[test]
fn zero_equals_a_distance_of_zero_metres() {
    assert_eq!(WorldDistance::from_metres(0.0), Ok(WorldDistance::ZERO));
}

#[test]
fn between_measures_along_each_axis_alone() {
    let origin = at(0.0, 0.0, 0.0);

    assert_eq!(
        WorldDistance::between(origin, at(2.5, 0.0, 0.0)).metres(),
        2.5
    );
    assert_eq!(
        WorldDistance::between(origin, at(0.0, 2.5, 0.0)).metres(),
        2.5
    );
    assert_eq!(
        WorldDistance::between(origin, at(0.0, 0.0, 2.5)).metres(),
        2.5
    );
}

#[test]
fn between_identical_positions_is_positive_zero() {
    let here = at(-4.0, 1.5, 9.0);

    assert_eq!(
        WorldDistance::between(here, here).metres().to_bits(),
        0.0_f64.to_bits()
    );
}

#[test]
fn between_the_far_corners_is_a_valid_distance() {
    // The widest possible span: 2 × limit on every axis.
    let across = WorldDistance::between(at(-LIMIT, -LIMIT, -LIMIT), at(LIMIT, LIMIT, LIMIT));

    assert_eq!(
        WorldDistance::from_metres(across.metres()),
        Ok(across),
        "`between` must only produce values `from_metres` accepts"
    );
}
