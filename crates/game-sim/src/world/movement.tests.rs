use super::{Creature, Intent, Terrain, next_stride};
use crate::{
    materials::test_table::soil,
    motion::Speed,
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
    world::{Acuity, Contacts, Physique, SenseAbility},
};

const LIMIT: f64 = WorldCoordinate::LIMIT_METRES;

fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).expect("test value is a valid coordinate")
}

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a valid distance")
}

fn heading(x: f64, y: f64, z: f64) -> Direction {
    Direction::from_components(x, y, z).expect("test value is a direction")
}

/// A 1.8 m body that steps 0.5 m and walks at 1.5 m/s: 0.05 m a tick at 30 ticks a second.
fn walker(position: WorldPosition, intent: Intent) -> Creature {
    Creature {
        position,
        physique: Physique {
            height: distance(1.8),
            step_height: distance(0.5),
            walking_speed: Speed::from_metres_per_second(1.5).expect("test value is a speed"),
            radius: distance(0.25),
            touch: SenseAbility {
                acuity: Acuity::new(std::num::NonZeroU16::MIN),
            },
            sight: SenseAbility {
                acuity: Acuity::new(std::num::NonZeroU16::MIN),
            },
        },
        intent,
        contacts: Contacts::default(),
    }
}

/// A floor with its top at 0 m, 20 m by 20 m around the origin, on a 0.25 m grid.
fn floor() -> Terrain {
    let mut terrain = Terrain::new(distance(0.25)).expect("test spacing is valid");
    let region = WorldBounds::new(at(-10.0, -10.0, -1.0), at(10.0, 10.0, 0.0))
        .expect("test bounds are ordered");
    terrain
        .fill(region, soil())
        .expect("test fills have volume");
    terrain
}

#[test]
fn standing_stays_put() {
    let creature = walker(at(1.0, 2.0, 0.0), Intent::Stop);

    assert_eq!(next_stride(&floor(), &creature).position, at(1.0, 2.0, 0.0));
}

#[test]
fn a_heading_straight_up_stays_put() {
    let creature = walker(at(1.0, 2.0, 0.0), Intent::Move(heading(0.0, 0.0, 1.0)));

    assert_eq!(next_stride(&floor(), &creature).position, at(1.0, 2.0, 0.0));
}

#[test]
fn a_move_past_the_edge_of_the_world_stays_put() {
    // No terrain is needed: the step fails before any ground is looked for.
    let edge = at(LIMIT, 0.0, 0.0);
    let creature = walker(edge, Intent::Move(heading(1.0, 0.0, 0.0)));

    assert_eq!(next_stride(&floor(), &creature).position, edge);
}

#[test]
fn one_tick_of_moving_east_goes_one_tick_of_travel() {
    let creature = walker(at(0.0, 0.0, 0.0), Intent::Move(heading(1.0, 0.0, 0.0)));

    let next = next_stride(&floor(), &creature).position;

    assert!((next.x.metres() - 0.05).abs() <= 1e-9, "moved to {next:?}");
    assert_eq!((next.y.metres(), next.z.metres()), (0.0, 0.0));
}
