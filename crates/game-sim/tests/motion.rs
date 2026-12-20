//! Spec 0004 R4: a speed covers a distance over time (`specs/0004-a-character-in-the-room.md`).
//!
//! Written before the implementation. Speed lives in `game_sim::motion`; it comes with the
//! character standing (step 1), because a character's `Physique` holds its walking speed.
//! Displacements and directions (R2, R3) come with walking (step 2). Distances that pass
//! through a division are compared within `TOLERANCE`; the rest are exact.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use game_sim::motion::{Speed, SpeedError};
use game_sim::spatial::WorldDistance;
use game_sim::time::SimDuration;

const TOLERANCE: f64 = 1e-9;

fn speed(metres_per_second: f64) -> Speed {
    Speed::from_metres_per_second(metres_per_second).expect("test value is a speed")
}

// R4: A speed covers a distance over time.

#[test]
fn a_speed_rejects_negative_and_non_finite_values() {
    assert_eq!(
        Speed::from_metres_per_second(-1.0),
        Err(SpeedError::Negative)
    );
    assert_eq!(
        Speed::from_metres_per_second(f64::NAN),
        Err(SpeedError::NotFinite)
    );
    assert_eq!(
        Speed::from_metres_per_second(f64::INFINITY),
        Err(SpeedError::NotFinite)
    );
}

#[test]
fn a_speed_covers_its_distance_over_time() {
    let one_second = speed(3.0).distance_in(SimDuration::from_ticks(30));
    let one_and_a_half = speed(1.5).distance_in(SimDuration::from_ticks(45));

    assert!((one_second.metres() - 3.0).abs() <= TOLERANCE);
    assert!((one_and_a_half.metres() - 2.25).abs() <= TOLERANCE);
}

#[test]
fn no_time_or_no_speed_covers_no_distance() {
    assert_eq!(
        speed(3.0).distance_in(SimDuration::from_ticks(0)),
        WorldDistance::ZERO
    );
    assert_eq!(
        speed(0.0).distance_in(SimDuration::from_ticks(30)),
        WorldDistance::ZERO
    );
}
