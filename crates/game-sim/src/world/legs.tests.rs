use super::{approached, off_the_wall, pace_share, steered, turned, walked};
use crate::{
    motion::{Force, Mass, Speed, TurnRate, Velocity},
    spatial::{Direction, WorldDistance},
    world::{Capsule, Physique},
};

fn way(x: f64, y: f64) -> Direction {
    Direction::from_components(x, y, 0.0).expect("test value is a direction")
}

fn body() -> Physique {
    body_of(80.0, 500.0, 1.0)
}

/// A body of `kilograms`, pushing with `newtons`, turning `turns` a second.
fn body_of(kilograms: f64, newtons: f64, turns: f64) -> Physique {
    let metres = |m| WorldDistance::from_metres(m).expect("test value is a distance");
    Physique {
        capsule: Capsule {
            height: metres(1.8),
            radius: metres(0.25),
            mass: Mass::from_kilograms(kilograms).expect("test value is a mass"),
            step_height: WorldDistance::from_metres(0.504).expect("test value is a distance"),
        },
        walking_speed: Speed::from_metres_per_second(1.5).expect("test value is a speed"),
        running_speed: Speed::from_metres_per_second(3.0).expect("test value is a speed"),
        strength: Force::from_newtons(newtons).expect("test value is a force"),
        turn_rate: TurnRate::from_turns_per_second(turns).expect("test value is a turn rate"),
        legs: WorldDistance::from_metres(0.9).expect("test value is a distance"),
        tuck: WorldDistance::from_metres(0.315).expect("test value is a distance"),
        mantle_reach: WorldDistance::from_metres(1.08).expect("test value is a distance"),
        senses: std::collections::BTreeMap::new(),
    }
}

#[test]
fn a_turn_takes_the_shorter_way() {
    // From north towards east is a quarter turn clockwise, not three quarters anticlockwise.
    let once = turned(way(0.0, 1.0), way(1.0, 0.0), &body());

    assert!(once.x() > 0.0, "turned towards east: {once:?}");
}

#[test]
fn a_turn_within_one_tick_arrives_exactly() {
    let near_east = way(1.0, 0.01);

    assert_eq!(turned(near_east, way(1.0, 0.0), &body()), way(1.0, 0.0));
}

#[test]
fn moving_into_a_wall_loses_only_the_part_into_it() {
    let moving = Velocity::from_metres_per_second(1.0, 1.0, -2.0).expect("test value");

    let kept = off_the_wall(moving, Some(way(1.0, 0.0)));

    assert_eq!((kept.x(), kept.y(), kept.z()), (0.0, 1.0, -2.0));
}

#[test]
fn moving_away_from_a_wall_keeps_it_all() {
    let moving = Velocity::from_metres_per_second(-1.0, 0.5, 0.0).expect("test value");

    assert_eq!(off_the_wall(moving, Some(way(1.0, 0.0))), moving);
}

fn velocity(x: f64, y: f64, z: f64) -> Velocity {
    Velocity::from_metres_per_second(x, y, z).expect("test value is a velocity")
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-12
}

// The arithmetic, with values that tell a slip apart (answers #192, #193, #206's mutants).

#[test]
fn a_tick_turns_by_the_turn_rate() {
    // Two turns a second for a thirtieth of a second: 0.4π/3 radians from north, clockwise.
    let by = 2.0 * std::f64::consts::TAU / 30.0;

    let after = turned(way(0.0, 1.0), way(1.0, 0.0), &body_of(80.0, 500.0, 2.0));

    assert!(
        near(after.x(), by.sin()) && near(after.y(), by.cos()),
        "{after:?}"
    );
}

#[test]
fn the_legs_change_the_velocity_by_strength_over_mass() {
    // 300 N on 60 kg is 5 m/s² : a thirtieth of a second gives 1/6 m/s towards the aim.
    let walked_off = walked(
        velocity(0.0, 0.0, 0.25),
        (Some(way(1.0, 0.0)), 2.0),
        &body_of(60.0, 300.0, 1.0),
        true,
    );

    assert!(
        near(walked_off.x(), 1.0 / 6.0) && near(walked_off.y(), 0.0),
        "{walked_off:?}"
    );
    assert!(near(walked_off.z(), 0.25), "its vertical part kept");
}

#[test]
fn approaching_moves_the_velocity_straight_towards_the_aim_by_the_reach() {
    let part = approached(velocity(1.0, 1.0, -2.0), (4.0, 5.0), 1.0);
    let whole = approached(velocity(1.0, 1.0, -2.0), (4.0, 5.0), 10.0);

    // The gap is (3, 4), 5 long: a reach of 1 is a fifth of it.
    assert!(
        near(part.x(), 1.6) && near(part.y(), 1.8) && near(part.z(), -2.0),
        "{part:?}"
    );
    assert!(
        near(whole.x(), 4.0) && near(whole.y(), 5.0),
        "all the way: {whole:?}"
    );
}

#[test]
fn against_a_slanted_wall_only_the_part_into_it_goes() {
    // Into (0.6, 0.8): of (1, 2) the part along it is 2.2; what is left is (1, 2) − 2.2 (0.6, 0.8).
    let kept = off_the_wall(velocity(1.0, 2.0, 0.5), Some(way(0.6, 0.8)));

    assert!(
        near(kept.x(), 1.0 - 1.32) && near(kept.y(), 2.0 - 1.76),
        "{kept:?}"
    );
    assert!(near(kept.z(), 0.5));
}

#[test]
fn steering_pulls_towards_the_take_off_and_the_share_of_the_walk() {
    // A share of 0.5: the aim is the take-off (1, 0) plus 0.75 m/s north, and the reach is half
    // of 500 N over 80 kg for a tick, 0.3125/3 m/s.
    let steered_to = steered(
        velocity(1.0, 0.0, -1.0),
        Some(way(0.0, 1.0)),
        &body(),
        (velocity(1.0, 0.0, 0.0), 0.5),
    );

    assert!(
        near(steered_to.x(), 1.0) && near(steered_to.y(), 0.3125 / 3.0),
        "{steered_to:?}"
    );
    assert!(near(steered_to.z(), -1.0), "its fall kept");
}

#[test]
fn the_pace_follows_the_angle_between_the_shares() {
    let north = way(0.0, 1.0);
    let third = std::f64::consts::FRAC_PI_3;

    // Sixty degrees off ahead: 0.7 + 0.3 × 0.5. A hundred and twenty: 0.7 − 0.2 × 0.5.
    let ahead_ish = pace_share(north, way(third.sin(), third.cos()));
    let back_ish = pace_share(north, way((2.0 * third).sin(), (2.0 * third).cos()));

    assert!(near(ahead_ish, 0.85), "{ahead_ish}");
    assert!(near(back_ish, 0.6), "{back_ish}");
}
