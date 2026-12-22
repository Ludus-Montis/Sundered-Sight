use super::SimDuration;

fn ticks(count: u64) -> SimDuration {
    SimDuration::from_ticks(count)
}

#[test]
fn just_under_half_a_tick_rounds_down() {
    // 16 ms is 0.48 ticks.
    assert_eq!(SimDuration::from_millis(16), ticks(0));
}

#[test]
fn just_over_half_a_tick_rounds_up() {
    // 17 ms is 0.51 ticks.
    assert_eq!(SimDuration::from_millis(17), ticks(1));
}

#[test]
fn a_remainder_can_round_up_to_a_whole_second() {
    // 999 ms is 29.97 ticks.
    assert_eq!(SimDuration::from_millis(999), ticks(30));
}

#[test]
fn the_remainder_after_whole_seconds_rounds_on_its_own() {
    // 1050 ms is 31.5 ticks: 30 for the second, and 1.5 rounding up to 2.
    assert_eq!(SimDuration::from_millis(1050), ticks(32));
}

#[test]
fn the_largest_millisecond_count_converts_without_overflowing() {
    // u64::MAX ms is 18_446_744_073_709_551 s and 615 ms; 615 ms is 18.45 ticks.
    let expected = 18_446_744_073_709_551 * 30 + 18;

    assert_eq!(SimDuration::from_millis(u64::MAX), ticks(expected));
}
