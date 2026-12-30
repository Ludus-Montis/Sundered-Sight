use super::{Creature, Intent, Terrain, along_wall, next_stride};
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

/// Asserts `found` slides along `x`, `y` at `share` of the pace.
fn assert_slides(found: Option<(Direction, f64)>, (x, y): (f64, f64), share: f64) {
    let (along, found_share) = found.expect("it slides");
    assert!(
        (along.x() - x).abs() < 1e-12 && (along.y() - y).abs() < 1e-12 && along.z().abs() < 1e-12,
        "slides along {along:?}, not ({x}, {y})"
    );
    assert!(
        (found_share - share).abs() < 1e-12,
        "at {found_share} of the pace, not {share}"
    );
}

#[test]
fn along_a_wall_to_the_north_a_heading_keeps_its_east() {
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let found = along_wall(heading(1.0, 1.0, 0.0), heading(0.0, 1.0, 0.0));
    assert_slides(found, (1.0, 0.0), half);
}

#[test]
fn along_a_slanting_wall_the_part_into_it_goes() {
    // A wall lying (0.6, 0.8): walking east, 0.6 of the heading is into it, so the slide
    // keeps (1, 0) - 0.6 (0.6, 0.8) = (0.64, -0.48), 0.8 of the pace.
    let found = along_wall(heading(1.0, 0.0, 0.0), heading(0.6, 0.8, 0.0));
    assert_slides(found, (0.8, -0.6), 0.8);
}

#[test]
fn walking_all_but_straight_at_a_wall_slides_not_at_all() {
    // A millionth of a radian off the wall's normal leaves a share below the least slide.
    let found = along_wall(heading(1.0, 1e-7, 0.0), heading(1.0, 0.0, 0.0));
    assert_eq!(found, None);
}

#[test]
fn walking_away_from_a_wall_is_not_slowed_by_it() {
    let found = along_wall(heading(-1.0, 0.0, 0.0), heading(1.0, 0.0, 0.0));
    assert_slides(found, (-1.0, 0.0), 1.0);
}
