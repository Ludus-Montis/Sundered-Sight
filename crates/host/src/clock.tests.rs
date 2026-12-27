use std::time::Duration;

use quantities::progress::Progress;

use super::Clock;
use crate::MAX_ADVANCE;

fn progress(value: f64) -> Progress {
    Progress::new(value).expect("test value is a progress")
}

#[test]
fn a_thirtieth_of_a_second_is_one_tick_with_nothing_carried() {
    let mut clock = Clock::default();

    assert_eq!(clock.advance(Duration::from_secs_f64(1.0 / 30.0)), 1);
    assert_eq!(clock.progress(), Progress::NONE);
}

#[test]
fn less_than_a_tick_is_carried() {
    let mut clock = Clock::default();

    assert_eq!(clock.advance(Duration::from_millis(10)), 0);
    assert_eq!(clock.progress(), progress(0.3));
}

#[test]
fn a_second_in_capped_calls_is_thirty_ticks() {
    let mut clock = Clock::default();

    let ticks: u64 = (0..4).map(|_| clock.advance(MAX_ADVANCE)).sum();

    assert_eq!(ticks, 30);
    assert_eq!(clock.progress(), Progress::NONE);
}

#[test]
fn a_long_call_is_capped() {
    let mut clock = Clock::default();

    assert_eq!(clock.advance(Duration::from_secs(3)), 7);
    assert_eq!(
        clock.progress(),
        progress(0.5),
        "7.5 ticks in the 250 ms cap"
    );
}
