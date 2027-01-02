//! Spec 0184 R14: angles, turns and acceleration (`specs/0184-a-body.md`, 4.2), the
//! vocabulary a body's joints and lean are written in.
//!
//! Written before the implementation. Angles and turns live in `quantities::spatial`,
//! acceleration in `quantities::motion`. Values that pass through trigonometry are compared
//! within `TOLERANCE`.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use quantities::{
    motion::{Acceleration, AccelerationError, Velocity},
    spatial::{Angle, AngleError, Direction, Rotation, WorldDisplacement},
    time::SimDuration,
};

const TOLERANCE: f64 = 1e-9;

fn degrees(value: f64) -> Angle {
    Angle::from_degrees(value).expect("test value is an angle")
}

fn axis(x: f64, y: f64, z: f64) -> Direction {
    Direction::from_components(x, y, z).expect("test value is a direction")
}

fn offset(x: f64, y: f64, z: f64) -> WorldDisplacement {
    WorldDisplacement::from_metres(x, y, z).expect("test value is a displacement")
}

fn velocity(x: f64, y: f64, z: f64) -> Velocity {
    Velocity::from_metres_per_second(x, y, z).expect("test value is a velocity")
}

fn parts(displacement: WorldDisplacement) -> (f64, f64, f64) {
    (
        displacement.x_metres(),
        displacement.y_metres(),
        displacement.z_metres(),
    )
}

fn assert_near(actual: (f64, f64, f64), expected: (f64, f64, f64)) {
    let close = (actual.0 - expected.0).abs() <= TOLERANCE
        && (actual.1 - expected.1).abs() <= TOLERANCE
        && (actual.2 - expected.2).abs() <= TOLERANCE;
    assert!(close, "expected about {expected:?}, got {actual:?}");
}

fn assert_angle_near(actual: Angle, expected_degrees: f64) {
    assert!(
        (actual.degrees() - expected_degrees).abs() <= 1e-7,
        "expected about {expected_degrees}°, got {}°",
        actual.degrees()
    );
}

/// A quarter turn about up (+z).
fn quarter_about_up() -> Rotation {
    Rotation::about(axis(0.0, 0.0, 1.0), degrees(90.0))
}

// R14: an angle is a finite number of radians or degrees.

#[test]
fn an_angle_is_finite() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(Angle::from_radians(value), Err(AngleError::NotFinite));
        assert_eq!(Angle::from_degrees(value), Err(AngleError::NotFinite));
    }
    assert!(
        Angle::from_radians(-7.5).is_ok(),
        "a negative angle is an angle"
    );
}

#[test]
fn degrees_and_radians_agree() {
    let half = degrees(180.0);
    assert!((half.radians() - std::f64::consts::PI).abs() <= TOLERANCE);
    assert_angle_near(
        Angle::from_radians(std::f64::consts::FRAC_PI_2).expect("a quarter turn"),
        90.0,
    );
    assert_angle_near(degrees(30.0).plus(degrees(15.0)), 45.0);
    assert_angle_near(degrees(30.0).less(degrees(45.0)), -15.0);
    assert_angle_near(degrees(30.0).scaled_by(0.5), 15.0);
    assert_angle_near(Angle::ZERO, 0.0);
}

// R14: a turn turns as the right hand does, keeps lengths, and composes in order.

#[test]
fn a_turn_turns_by_the_right_hand() {
    // A quarter turn about up takes east (+x) to north (+y), and north to west.
    assert_near(
        parts(quarter_about_up().apply(offset(1.0, 0.0, 0.0))),
        (0.0, 1.0, 0.0),
    );
    assert_near(
        parts(quarter_about_up().apply(offset(0.0, 2.0, 0.0))),
        (-2.0, 0.0, 0.0),
    );
    // About east, up goes to south.
    let about_east = Rotation::about(axis(1.0, 0.0, 0.0), degrees(90.0));
    assert_near(
        parts(about_east.apply(offset(0.0, 0.0, 1.0))),
        (0.0, -1.0, 0.0),
    );
    // No turn leaves everything where it was.
    assert_near(
        parts(Rotation::IDENTITY.apply(offset(0.3, -0.2, 0.9))),
        (0.3, -0.2, 0.9),
    );
}

#[test]
fn a_turn_then_its_inverse_is_none() {
    let turn = Rotation::about(axis(1.0, 2.0, -0.5), degrees(73.0));
    let there_and_back = turn.then(turn.inverse());
    assert_near(
        parts(there_and_back.apply(offset(0.4, 0.1, -0.7))),
        (0.4, 0.1, -0.7),
    );
    assert_angle_near(there_and_back.angle_to(Rotation::IDENTITY), 0.0);
}

#[test]
fn turns_compose_in_order() {
    // A quarter turn about up, then a quarter turn about east: east goes to north, then up.
    let about_east = Rotation::about(axis(1.0, 0.0, 0.0), degrees(90.0));
    let both = quarter_about_up().then(about_east);
    assert_near(parts(both.apply(offset(1.0, 0.0, 0.0))), (0.0, 0.0, 1.0));
    // The other order takes east first to east (about east), then to north.
    let other = about_east.then(quarter_about_up());
    assert_near(parts(other.apply(offset(1.0, 0.0, 0.0))), (0.0, 1.0, 0.0));
}

#[test]
fn a_turn_keeps_lengths_however_often_it_is_composed() {
    // Ten thousand small turns add up to a whole number of turns, and keep their unit length.
    let small = Rotation::about(axis(0.2, -0.7, 0.4), degrees(0.036));
    let many = (0..10_000).fold(Rotation::IDENTITY, |sum, _| sum.then(small));
    let (x, y, z) = parts(many.apply(offset(3.0, 0.0, 4.0)));
    let length = (x * x + y * y + z * z).sqrt();
    assert!(
        (length - 5.0).abs() <= 1e-6,
        "a turn keeps lengths, got {length}"
    );
}

#[test]
fn angle_to_measures_the_turn_between() {
    let a = Rotation::about(axis(0.0, 0.0, 1.0), degrees(20.0));
    let b = Rotation::about(axis(0.0, 0.0, 1.0), degrees(65.0));
    assert_angle_near(a.angle_to(b), 45.0);
    assert_angle_near(b.angle_to(a), 45.0);
}

// R14: a share of the way between two turns lies between them, at the ends on each.

#[test]
fn a_share_of_the_way_lies_between() {
    let from = Rotation::IDENTITY;
    let to = quarter_about_up();
    assert_angle_near(from.towards(to, 0.0).angle_to(from), 0.0);
    assert_angle_near(from.towards(to, 1.0).angle_to(to), 0.0);
    let half = from.towards(to, 0.5);
    assert_angle_near(half.angle_to(from), 45.0);
    assert_angle_near(half.angle_to(to), 45.0);
    // A share outside 0 to 1 is held at its end.
    assert_angle_near(from.towards(to, 1.5).angle_to(to), 0.0);
    assert_angle_near(from.towards(to, -0.5).angle_to(from), 0.0);
}

// R14: an acceleration is the change of velocity over the time it took.

#[test]
fn acceleration_is_the_change_over_the_time() {
    let half_second = SimDuration::from_ticks(15);
    let change = Acceleration::between(
        velocity(0.0, 0.0, 0.0),
        velocity(1.5, 0.0, -3.0),
        half_second,
    )
    .expect("half a second is time");
    assert_near((change.x(), change.y(), change.z()), (3.0, 0.0, -6.0));
    let flat = change.horizontal();
    assert_near((flat.x(), flat.y(), flat.z()), (3.0, 0.0, 0.0));
    let none = Acceleration::ZERO;
    assert_near((none.x(), none.y(), none.z()), (0.0, 0.0, 0.0));
}

#[test]
fn acceleration_needs_time() {
    assert_eq!(
        Acceleration::between(
            velocity(0.0, 0.0, 0.0),
            velocity(1.0, 0.0, 0.0),
            SimDuration::from_ticks(0)
        ),
        Err(AccelerationError::NoTime)
    );
}

// R14, over turns about a slanted axis, where every part of the quaternion counts (the
// mutants of #228: turns about one world axis leave most of its parts at zero).

/// The axis through (1, 1, 1): a third of a turn about it takes east to north, north to up and
/// up to east.
fn corner() -> Direction {
    axis(1.0, 1.0, 1.0)
}

#[test]
fn a_turn_about_a_slanted_axis_turns_every_part() {
    let third = Rotation::about(corner(), degrees(120.0));
    assert_near(parts(third.apply(offset(1.0, 0.0, 0.0))), (0.0, 1.0, 0.0));
    assert_near(parts(third.apply(offset(0.0, 1.0, 0.0))), (0.0, 0.0, 1.0));
    assert_near(parts(third.apply(offset(0.0, 0.0, 1.0))), (1.0, 0.0, 0.0));
}

#[test]
fn turns_about_a_slanted_axis_compose() {
    let sixth = Rotation::about(corner(), degrees(60.0));
    let third = sixth.then(sixth);
    assert_near(parts(third.apply(offset(1.0, 0.0, 0.0))), (0.0, 1.0, 0.0));
    let two_thirds = third.then(third);
    assert_near(
        parts(two_thirds.apply(offset(1.0, 0.0, 0.0))),
        (0.0, 0.0, 1.0),
    );
}

#[test]
fn angle_to_measures_a_slanted_turn() {
    let turn = Rotation::about(axis(1.0, 1.0, 0.0), degrees(60.0));
    assert_angle_near(Rotation::IDENTITY.angle_to(turn), 60.0);
    assert_angle_near(turn.angle_to(Rotation::IDENTITY), 60.0);
}

#[test]
fn a_share_of_a_slanted_turn_lies_along_it() {
    let (from, to) = (
        Rotation::about(corner(), degrees(20.0)),
        Rotation::about(corner(), degrees(140.0)),
    );
    let expected = Rotation::about(corner(), degrees(50.0));
    assert_angle_near(from.towards(to, 0.25).angle_to(expected), 0.0);
}

#[test]
fn a_share_of_the_way_goes_the_short_way_round() {
    // 340° about the axis is -20°: a quaternion with its w below zero, the long way round.
    let slant = axis(1.0, 2.0, 3.0);
    let (from, to) = (
        Rotation::about(slant, degrees(10.0)),
        Rotation::about(slant, degrees(340.0)),
    );
    let expected = Rotation::about(slant, degrees(-5.0));
    assert_angle_near(from.towards(to, 0.5).angle_to(expected), 0.0);
}

#[test]
fn acceleration_is_the_change_from_any_velocity() {
    let half_second = SimDuration::from_ticks(15);
    let change = Acceleration::between(
        velocity(1.0, 2.0, 0.5),
        velocity(2.0, 5.0, 0.5),
        half_second,
    )
    .expect("half a second is time");
    assert_near((change.x(), change.y(), change.z()), (2.0, 6.0, 0.0));
}
