use super::{Direction, DirectionError};

/// Normalising goes through a division and a square root, so results are compared within this.
const TOLERANCE: f64 = 1e-12;

fn parts(x: f64, y: f64, z: f64) -> (f64, f64, f64) {
    let direction = Direction::from_components(x, y, z).expect("test value is a direction");
    (direction.x, direction.y, direction.z)
}

fn assert_near(actual: (f64, f64, f64), expected: (f64, f64, f64)) {
    let close = (actual.0 - expected.0).abs() <= TOLERANCE
        && (actual.1 - expected.1).abs() <= TOLERANCE
        && (actual.2 - expected.2).abs() <= TOLERANCE;
    assert!(close, "expected about {expected:?}, got {actual:?}");
}

#[test]
fn a_single_negative_axis_keeps_its_sign() {
    // The largest value here is 0.0: scaling must use the largest magnitude.
    assert_near(parts(-3.0, 0.0, 0.0), (-1.0, 0.0, 0.0));
}

#[test]
fn all_negative_parts_are_not_flipped() {
    // The largest value here is negative: dividing by it would reverse the direction.
    let third = 1.0 / 3.0;

    assert_near(
        parts(-1.0, -2.0, -2.0),
        (-third, -2.0 * third, -2.0 * third),
    );
}

#[test]
fn mixed_signs_are_kept_per_axis() {
    assert_near(parts(3.0, -4.0, 0.0), (0.6, -0.8, 0.0));
}

#[test]
fn a_direction_from_tiny_parts_is_still_a_unit_vector() {
    // Squared directly, 1e-310 underflows to zero; scaling first avoids that.
    let half = std::f64::consts::FRAC_1_SQRT_2;

    assert_near(parts(1e-310, 0.0, 1e-310), (half, 0.0, half));
}

#[test]
fn the_smallest_positive_part_is_a_direction() {
    assert_near(parts(0.0, 5e-324, 0.0), (0.0, 1.0, 0.0));
}

#[test]
fn parts_of_very_different_sizes_point_along_the_largest() {
    // 1e-300 / 1e300 is below the smallest f64, so the tiny part becomes zero.
    assert_near(parts(1e300, 1e-300, 0.0), (1.0, 0.0, 0.0));
}

#[test]
fn every_direction_has_length_one() {
    let inputs = [
        (1.0, 2.0, 3.0),
        (-7.0, 0.5, 1e-3),
        (1e-200, 1e-200, 1e-200),
        (1e300, -1e300, 1e300),
        (f64::MAX, f64::MAX, f64::MAX),
    ];

    for (x, y, z) in inputs {
        let (dx, dy, dz) = parts(x, y, z);
        let length = (dx * dx + dy * dy + dz * dz).sqrt();
        assert!(
            (length - 1.0).abs() <= TOLERANCE,
            "({x}, {y}, {z}) gave length {length}"
        );
    }
}

#[test]
fn a_negative_zero_vector_has_no_direction() {
    assert_eq!(
        Direction::from_components(-0.0, -0.0, -0.0),
        Err(DirectionError::Zero)
    );
}

#[test]
fn a_part_that_is_not_finite_is_rejected_on_any_axis() {
    let not_finite = Err(DirectionError::NotFinite);

    assert_eq!(Direction::from_components(1.0, f64::NAN, 0.0), not_finite);
    assert_eq!(
        Direction::from_components(1.0, 0.0, f64::NEG_INFINITY),
        not_finite
    );
}

#[test]
fn not_finite_wins_over_zero() {
    // NaN is not zero, so the check order matters only for what is reported.
    assert_eq!(
        Direction::from_components(0.0, 0.0, f64::NAN),
        Err(DirectionError::NotFinite)
    );
}
