use super::{SimDuration, SimTime};

#[test]
fn the_start_is_zero_ticks() {
    assert_eq!(SimTime::START.ticks, 0);
}

#[test]
fn adding_a_duration_adds_its_ticks() {
    let later = SimTime::START + SimDuration::from_ticks(4) + SimDuration::from_ticks(3);

    assert_eq!(later.ticks, 7);
}

#[test]
fn adding_past_the_end_stops_at_the_largest_tick() {
    let near_the_end = SimTime::START + SimDuration::from_ticks(u64::MAX - 1);

    let past = near_the_end + SimDuration::from_ticks(5);

    assert_eq!(past.ticks, u64::MAX);
}
