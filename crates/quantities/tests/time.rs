//! Spec 0004 R1: simulation time (`specs/0004-a-character-in-the-room.md`).
//!
//! Written before the implementation. The world's clock (a new world's time, one tick per
//! step) is tested in `world.rs`; this file covers the time types themselves.

use quantities::time::{SimDuration, SimTime, TICKS_PER_SECOND};

fn ticks(count: u64) -> SimDuration {
    SimDuration::from_ticks(count)
}

// R1: Time advances in whole ticks.

#[test]
fn there_are_thirty_ticks_a_second() {
    assert_eq!(TICKS_PER_SECOND, 30);
    assert_eq!(SimDuration::from_millis(1000), ticks(30));
    assert_eq!(SimDuration::from_millis(1500), ticks(45));
}

#[test]
fn a_duration_reads_back_its_ticks() {
    assert_eq!(ticks(7).ticks(), 7);
}

#[test]
fn milliseconds_become_the_nearest_whole_tick() {
    // 10 ms is 0.3 ticks, 20 ms is 0.6, 40 ms is 1.2.
    assert_eq!(SimDuration::from_millis(10), ticks(0));
    assert_eq!(SimDuration::from_millis(20), ticks(1));
    assert_eq!(SimDuration::from_millis(40), ticks(1));
}

#[test]
fn half_a_tick_rounds_up() {
    // 50 ms is 1.5 ticks.
    assert_eq!(SimDuration::from_millis(50), ticks(2));
}

#[test]
fn adding_a_duration_moves_time_on_by_its_ticks() {
    let later = SimTime::START + ticks(2) + ticks(3);

    assert_eq!(later, SimTime::START + ticks(5));
    assert_eq!(SimTime::START + ticks(0), SimTime::START);
}

#[test]
fn later_times_are_greater() {
    assert!(SimTime::START + ticks(3) > SimTime::START + ticks(2));
    assert!(ticks(3) > ticks(2));
}

#[test]
fn time_stops_at_its_end_rather_than_overflowing() {
    let end = SimTime::START + ticks(u64::MAX);

    assert_eq!(end + ticks(1), end);
}

// Spec 0184, 4.1 point 2 (the review of #202): how long a push lasts, as a duration.

#[test]
fn a_duration_is_so_many_seconds() {
    const HALF_A_SECOND: SimDuration = SimDuration::from_ticks(15);

    assert!((HALF_A_SECOND.seconds() - 0.5).abs() < 1e-12);
    assert!(ticks(0).seconds().abs() < 1e-12);
}
