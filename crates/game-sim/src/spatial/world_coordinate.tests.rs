use super::{CoordinateError, WorldCoordinate};

const LIMIT: f64 = WorldCoordinate::LIMIT_METRES;

#[test]
fn rejects_the_next_value_past_the_limit() {
    assert_eq!(
        WorldCoordinate::from_metres(LIMIT.next_up()),
        Err(CoordinateError::OutOfRange)
    );
    assert_eq!(
        WorldCoordinate::from_metres((-LIMIT).next_down()),
        Err(CoordinateError::OutOfRange)
    );
}

#[test]
fn accepts_the_value_just_inside_the_limit() {
    let inside = LIMIT.next_down();

    assert_eq!(
        WorldCoordinate::from_metres(inside).map(WorldCoordinate::metres),
        Ok(inside)
    );
}

#[test]
fn negative_zero_is_stored_with_the_bits_of_positive_zero() {
    let from_negative = WorldCoordinate::from_metres(-0.0).map(WorldCoordinate::metres);

    assert_eq!(from_negative.map(f64::to_bits), Ok(0.0_f64.to_bits()));
}

#[test]
fn positive_zero_is_kept() {
    let zero = WorldCoordinate::from_metres(0.0).map(WorldCoordinate::metres);

    assert_eq!(zero.map(f64::to_bits), Ok(0.0_f64.to_bits()));
}

#[test]
fn keeps_the_smallest_magnitudes() {
    for value in [f64::MIN_POSITIVE, -f64::MIN_POSITIVE, 5e-324, -5e-324] {
        assert_eq!(
            WorldCoordinate::from_metres(value).map(WorldCoordinate::metres),
            Ok(value),
            "{value:e}"
        );
    }
}

#[test]
fn not_finite_wins_over_out_of_range() {
    // Infinity is also beyond the limit; the more specific reason is reported.
    assert_eq!(
        WorldCoordinate::from_metres(f64::INFINITY),
        Err(CoordinateError::NotFinite)
    );
}
