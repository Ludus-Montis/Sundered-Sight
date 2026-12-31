use super::{BodyExtent, Terrain, along_wall, ground_stride};
use crate::{
    materials::test_table::soil,
    spatial::{
        Direction, WorldBounds, WorldCoordinate, WorldDisplacement, WorldDistance, WorldPosition,
    },
};

const LIMIT: f64 = WorldCoordinate::LIMIT_METRES;

fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).expect("test value is a coordinate")
}

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a distance")
}

fn heading(x: f64, y: f64, z: f64) -> Direction {
    Direction::from_components(x, y, z).expect("test value is a direction")
}

fn travel(x: f64, y: f64, z: f64) -> WorldDisplacement {
    WorldDisplacement::from_metres(x, y, z).expect("test value is a displacement")
}

/// A 1.8 m body, 0.25 m round, that steps 0.5 m.
fn body() -> BodyExtent {
    BodyExtent {
        height: distance(1.8),
        step_height: distance(0.5),
        radius: distance(0.25),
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
fn no_travel_stays_put() {
    let stride = ground_stride(&floor(), at(1.0, 2.0, 0.0), body(), travel(0.0, 0.0, 0.0));

    assert_eq!(stride.position, at(1.0, 2.0, 0.0));
    assert!(!stride.walked_off);
}

#[test]
fn travel_straight_up_stays_put() {
    let stride = ground_stride(&floor(), at(1.0, 2.0, 0.0), body(), travel(0.0, 0.0, 0.3));

    assert_eq!(stride.position, at(1.0, 2.0, 0.0));
}

#[test]
fn a_move_past_the_edge_of_the_world_stays_put() {
    // No terrain is needed: the step fails before any ground is looked for.
    let edge = at(LIMIT, 0.0, 0.0);

    assert_eq!(
        ground_stride(&floor(), edge, body(), travel(0.05, 0.0, 0.0)).position,
        edge
    );
}

#[test]
fn a_tick_of_travel_east_goes_that_far() {
    let next = ground_stride(&floor(), at(0.0, 0.0, 0.0), body(), travel(0.05, 0.0, 0.0)).position;

    assert!((next.x.metres() - 0.05).abs() <= 1e-9, "moved to {next:?}");
    assert_eq!((next.y.metres(), next.z.metres()), (0.0, 0.0));
}

#[test]
fn past_the_floor_s_edge_it_walks_off() {
    let stride = ground_stride(&floor(), at(9.98, 0.0, 0.0), body(), travel(0.05, 0.0, 0.0));

    assert!(stride.walked_off, "nothing underfoot past 10 m");
    assert!((stride.position.x.metres() - 10.03).abs() <= 1e-9);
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
