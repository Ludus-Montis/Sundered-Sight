use super::{SimDuration, Speed, SpeedError, WorldDistance};

#[test]
fn a_distance_too_large_to_hold_saturates_at_max() {
    let speed = Speed::from_metres_per_second(1e300).expect("test value is a valid speed");

    let distance = speed.distance_in(SimDuration::from_ticks(u64::MAX));

    assert_eq!(distance, WorldDistance::MAX);
}

#[test]
fn negative_zero_is_a_speed_stored_with_the_bits_of_positive_zero() {
    let speed = Speed::from_metres_per_second(-0.0).expect("-0.0 is not below zero");

    assert_eq!(speed.metres_per_second.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn rejects_the_smallest_negative_value() {
    assert_eq!(
        Speed::from_metres_per_second(-5e-324),
        Err(SpeedError::Negative)
    );
}

#[test]
fn negative_infinity_is_not_finite_rather_than_negative() {
    assert_eq!(
        Speed::from_metres_per_second(f64::NEG_INFINITY),
        Err(SpeedError::NotFinite)
    );
}

#[test]
fn one_tick_covers_a_thirtieth_of_a_second() {
    let speed = Speed::from_metres_per_second(30.0).expect("test value is a valid speed");

    let distance = speed.distance_in(SimDuration::from_ticks(1));

    assert!((distance.metres() - 1.0).abs() <= 1e-12);
}
