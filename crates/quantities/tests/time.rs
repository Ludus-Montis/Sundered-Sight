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

// Decision 0184-16: a span of time in seconds, any fraction of a tick, for how long a
// movement takes; simulation truth still counts whole ticks.

#[expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]
mod time_span {
    use quantities::time::{SimDuration, TimeSpan, TimeSpanError};

    fn span(seconds: f64) -> TimeSpan {
        TimeSpan::from_seconds(seconds).expect("test value is a span")
    }

    #[test]
    fn a_span_holds_its_seconds() {
        assert!((span(0.37).seconds() - 0.37).abs() < 1e-12);
        assert!(TimeSpan::ZERO.seconds().abs() < f64::EPSILON);
    }

    #[test]
    fn a_span_is_finite_and_never_negative() {
        assert_eq!(
            TimeSpan::from_seconds(f64::NAN),
            Err(TimeSpanError::NotFinite)
        );
        assert_eq!(
            TimeSpan::from_seconds(f64::INFINITY),
            Err(TimeSpanError::NotFinite)
        );
        assert_eq!(TimeSpan::from_seconds(-0.1), Err(TimeSpanError::Negative));
        assert_eq!(TimeSpan::from_seconds(-0.0), Ok(TimeSpan::ZERO));
    }

    #[test]
    fn a_span_of_ticks_is_their_seconds() {
        let tick = TimeSpan::of(SimDuration::from_ticks(3));
        assert!((tick.seconds() - 0.1).abs() < 1e-12);
    }

    #[test]
    fn spans_compare_and_scale() {
        assert!(span(0.2) < span(0.3));
        assert_eq!(span(0.2).min(span(0.3)), span(0.2));
        assert_eq!(span(0.2).max(span(0.3)), span(0.3));
        assert!((span(0.2).scaled_by(1.5).seconds() - 0.3).abs() < 1e-12);
        assert_eq!(span(0.2).scaled_by(-1.0), TimeSpan::ZERO, "never negative");
        assert!((span(0.1).share_of(span(0.4)) - 0.25).abs() < 1e-12);
        assert!(
            span(0.1).share_of(TimeSpan::ZERO).is_infinite(),
            "a share of no time is unbounded"
        );
    }
}
