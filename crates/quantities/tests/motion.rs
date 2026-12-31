//! Spec 0004 R2–R4: the vocabulary of motion (`specs/0004-a-character-in-the-room.md`), and
//! spec 0184 R1: mass, force, impulse, velocity and turn rate (`specs/0184-a-body.md`, 4.1).
//!
//! Written before the implementation. Displacements and directions live in
//! `quantities::spatial`, speed in `quantities::motion`. Values that pass through a square root
//! or a division are compared within `TOLERANCE`; the rest are exact.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use quantities::{
    motion::{
        Force, ForceError, Impulse, ImpulseError, Mass, MassError, Speed, SpeedError, TurnRate,
        TurnRateError, Velocity, VelocityError,
    },
    spatial::{
        CoordinateError, Direction, DirectionError, DisplacementError, WorldCoordinate,
        WorldDisplacement, WorldDistance, WorldPosition,
    },
    time::SimDuration,
};

const LIMIT: f64 = WorldCoordinate::LIMIT_METRES;
const TOLERANCE: f64 = 1e-9;

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let coordinate = |m| WorldCoordinate::from_metres(m).expect("test value is a coordinate");
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn offset(x: f64, y: f64, z: f64) -> WorldDisplacement {
    WorldDisplacement::from_metres(x, y, z).expect("test value is a displacement")
}

fn direction(x: f64, y: f64, z: f64) -> Direction {
    Direction::from_components(x, y, z).expect("test value is a direction")
}

fn metres(value: f64) -> WorldDistance {
    WorldDistance::from_metres(value).expect("test value is a distance")
}

fn speed(metres_per_second: f64) -> Speed {
    Speed::from_metres_per_second(metres_per_second).expect("test value is a speed")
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

// R2: A displacement moves a position, and stays within the world.

#[test]
fn a_displacement_reads_back_its_parts() {
    assert_eq!(parts(offset(1.5, -2.0, 0.25)), (1.5, -2.0, 0.25));
}

#[test]
fn a_displacement_rejects_parts_that_are_not_finite() {
    let not_finite = Err(DisplacementError::NotFinite);

    assert_eq!(
        WorldDisplacement::from_metres(f64::NAN, 0.0, 0.0),
        not_finite
    );
    assert_eq!(
        WorldDisplacement::from_metres(0.0, f64::INFINITY, 0.0),
        not_finite
    );
    assert_eq!(
        WorldDisplacement::from_metres(0.0, 0.0, f64::NEG_INFINITY),
        not_finite
    );
}

#[test]
fn displacing_a_position_moves_it_by_each_part() {
    let moved = at(1.0, 2.0, 3.0).displaced_by(offset(1.5, -2.0, 0.25));

    assert_eq!(moved, Ok(at(2.5, 0.0, 3.25)));
}

#[test]
fn displacing_works_in_negative_space() {
    let moved = at(-10.0, -20.0, -5.0).displaced_by(offset(-1.5, 2.0, -0.25));

    assert_eq!(moved, Ok(at(-11.5, -18.0, -5.25)));
}

#[test]
fn displacing_past_the_world_limit_fails() {
    let out_of_range = Err(CoordinateError::OutOfRange);

    assert_eq!(
        at(LIMIT, 0.0, 0.0).displaced_by(offset(1.0, 0.0, 0.0)),
        out_of_range
    );
    assert_eq!(
        at(0.0, 0.0, -LIMIT).displaced_by(offset(0.0, 0.0, -1.0)),
        out_of_range
    );
}

#[test]
fn the_displacement_to_a_position_is_the_offset_to_it() {
    let offset_between = at(1.0, 2.0, 3.0).displacement_to(at(4.0, 0.0, 3.5));

    assert_eq!(parts(offset_between), (3.0, -2.0, 0.5));
}

#[test]
fn following_the_displacement_to_a_position_arrives_there() {
    let (from, to) = (at(1.5, -2.0, 3.0), at(-4.25, 6.0, 0.5));

    assert_eq!(from.displaced_by(from.displacement_to(to)), Ok(to));
}

#[test]
fn the_displacement_across_the_whole_world_is_representable() {
    let across = at(-LIMIT, -LIMIT, -LIMIT).displacement_to(at(LIMIT, LIMIT, LIMIT));

    assert_eq!(parts(across), (2.0 * LIMIT, 2.0 * LIMIT, 2.0 * LIMIT));
}

#[test]
fn a_displacement_along_a_direction_goes_that_far_that_way() {
    let along = WorldDisplacement::along(direction(3.0, 4.0, 0.0), metres(10.0));

    assert_near(parts(along), (6.0, 8.0, 0.0));
}

// R3: A direction is a unit vector.

#[test]
fn a_direction_is_scaled_to_length_one() {
    let up_y = direction(0.0, 2.0, 0.0);
    let slanted = direction(3.0, 4.0, 0.0);

    assert_eq!((up_y.x(), up_y.y(), up_y.z()), (0.0, 1.0, 0.0));
    assert_near((slanted.x(), slanted.y(), slanted.z()), (0.6, 0.8, 0.0));
}

#[test]
fn a_direction_from_very_large_parts_is_still_a_unit_vector() {
    let large = direction(1e200, 0.0, 1e200);
    let half = std::f64::consts::FRAC_1_SQRT_2;

    assert_near((large.x(), large.y(), large.z()), (half, 0.0, half));
}

#[test]
fn a_zero_vector_has_no_direction() {
    assert_eq!(
        Direction::from_components(0.0, 0.0, 0.0),
        Err(DirectionError::Zero)
    );
}

#[test]
fn a_direction_rejects_parts_that_are_not_finite() {
    let not_finite = Err(DirectionError::NotFinite);

    assert_eq!(Direction::from_components(f64::NAN, 1.0, 0.0), not_finite);
    assert_eq!(
        Direction::from_components(f64::INFINITY, 0.0, 0.0),
        not_finite
    );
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

// Spec 0184 R1: mass, force, impulse, velocity and turn rate.

fn kilograms(value: f64) -> Mass {
    Mass::from_kilograms(value).expect("test value is a mass")
}

fn velocity(x: f64, y: f64, z: f64) -> Velocity {
    Velocity::from_metres_per_second(x, y, z).expect("test value is a velocity")
}

fn axes(v: Velocity) -> (f64, f64, f64) {
    (v.x(), v.y(), v.z())
}

#[test]
fn each_motion_quantity_refuses_what_it_cannot_be() {
    assert_eq!(Mass::from_kilograms(f64::NAN), Err(MassError::NotFinite));
    assert_eq!(Mass::from_kilograms(0.0), Err(MassError::NotPositive));
    assert_eq!(Mass::from_kilograms(-1.0), Err(MassError::NotPositive));
    assert_eq!(
        Force::from_newtons(f64::INFINITY),
        Err(ForceError::NotFinite)
    );
    assert_eq!(Force::from_newtons(-0.5), Err(ForceError::Negative));
    assert!(Force::from_newtons(0.0).is_ok());
    assert_eq!(
        Impulse::from_newton_seconds(0.0, f64::NAN, 0.0),
        Err(ImpulseError::NotFinite)
    );
    assert_eq!(
        Velocity::from_metres_per_second(f64::INFINITY, 0.0, 0.0),
        Err(VelocityError::NotFinite)
    );
    assert_eq!(
        TurnRate::from_turns_per_second(f64::NAN),
        Err(TurnRateError::NotFinite)
    );
    assert_eq!(
        TurnRate::from_turns_per_second(0.0),
        Err(TurnRateError::NotPositive)
    );
}

#[test]
fn each_motion_quantity_reads_back_its_value() {
    assert!((kilograms(80.0).kilograms() - 80.0).abs() <= TOLERANCE);
    let force = Force::from_newtons(500.0).expect("test value is a force");
    assert!((force.newtons() - 500.0).abs() <= TOLERANCE);
    let rate = TurnRate::from_turns_per_second(1.0).expect("test value is a turn rate");
    assert!((rate.turns_per_second() - 1.0).abs() <= TOLERANCE);
    let push = Impulse::from_newton_seconds(1.0, -2.0, 3.0).expect("test value is an impulse");
    assert_near((push.x(), push.y(), push.z()), (1.0, -2.0, 3.0));
}

#[test]
fn an_impulse_over_a_mass_is_a_change_of_velocity() {
    let push = Impulse::from_newton_seconds(40.0, -20.0, 8.0).expect("test value is an impulse");

    assert_near(axes(push.over(kilograms(80.0))), (0.5, -0.25, 0.1));
}

#[test]
fn an_impulse_along_a_direction_has_that_size_that_way() {
    let push = Impulse::along(direction(0.0, -2.0, 0.0), 40.0);

    assert_near((push.x(), push.y(), push.z()), (0.0, -40.0, 0.0));
}

#[test]
fn a_velocity_moves_by_its_speed_over_time() {
    let moving = velocity(3.0, 0.0, -4.0);

    assert!((moving.speed().metres_per_second() - 5.0).abs() <= TOLERANCE);
    assert_near(
        parts(moving.displacement_in(SimDuration::from_ticks(15))),
        (1.5, 0.0, -2.0),
    );
    assert_near(axes(moving.horizontal()), (3.0, 0.0, 0.0));
    assert_near(axes(moving.plus(velocity(-1.0, 2.0, 4.0))), (2.0, 2.0, 0.0));
    assert_near(axes(Velocity::ZERO), (0.0, 0.0, 0.0));
}
