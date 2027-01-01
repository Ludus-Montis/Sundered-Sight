use super::{off_the_wall, turned};
use crate::{
    motion::{Force, Mass, Speed, TurnRate, Velocity},
    spatial::{Direction, WorldDistance},
    world::{Capsule, Physique},
};

fn way(x: f64, y: f64) -> Direction {
    Direction::from_components(x, y, 0.0).expect("test value is a direction")
}

fn body() -> Physique {
    let metres = |m| WorldDistance::from_metres(m).expect("test value is a distance");
    Physique {
        capsule: Capsule {
            height: metres(1.8),
            radius: metres(0.25),
            mass: Mass::from_kilograms(80.0).expect("test value is a mass"),
        },
        walking_speed: Speed::from_metres_per_second(1.5).expect("test value is a speed"),
        running_speed: Speed::from_metres_per_second(3.0).expect("test value is a speed"),
        strength: Force::from_newtons(500.0).expect("test value is a force"),
        turn_rate: TurnRate::from_turns_per_second(1.0).expect("test value is a turn rate"),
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
