use super::{SimDuration, Speed, WorldDistance};

#[test]
fn a_distance_too_large_to_hold_saturates_at_max() {
    let speed = Speed::from_metres_per_second(1e300).expect("test value is a valid speed");

    let distance = speed.distance_in(SimDuration::from_ticks(u64::MAX));

    assert_eq!(distance, WorldDistance::MAX);
}
