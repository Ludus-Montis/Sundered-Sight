use std::f64::consts::TAU;

use super::{AROUND, BodyExtent, clear_in_air, pressed_against, way_out_in_air};
use crate::{
    materials::test_table::soil,
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
    terrain::Terrain,
};

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let c = |m| WorldCoordinate::from_metres(m).expect("test value is a coordinate");
    WorldPosition::new(c(x), c(y), c(z))
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a distance")
}

/// A body 1.8 m tall, 0.25 m round, stepping 0.5 m: its side is probed from 0.5 m to 1.8 m.
fn body() -> BodyExtent {
    BodyExtent {
        height: distance(1.8),
        step_height: distance(0.5),
        radius: distance(0.25),
    }
}

/// Terrain on a 0.25 m grid, solid soil inside `min` to `max`.
fn solid(min: (f64, f64, f64), max: (f64, f64, f64)) -> Terrain {
    let mut terrain = Terrain::new(distance(0.25)).expect("test spacing is valid");
    let bounds = WorldBounds::new(at(min.0, min.1, min.2), at(max.0, max.1, max.2))
        .expect("test bounds are ordered");
    terrain
        .fill(bounds, soil())
        .expect("test fills have volume");
    terrain
}

fn heading(x: f64, y: f64) -> Direction {
    Direction::from_components(x, y, 0.0).expect("test value is a direction")
}

#[test]
fn the_sixteen_directions_go_round_evenly() {
    for (k, &(x, y)) in (0_u32..).zip(AROUND.iter()) {
        assert!((x.hypot(y) - 1.0).abs() < 1e-12, "direction {k} is a unit");
        let turned = y.atan2(x).rem_euclid(TAU);
        let expected = f64::from(k) * TAU / 16.0;
        assert!(
            (turned - expected).abs() < 1e-12,
            "direction {k} lies at {turned} radians, not {expected}"
        );
    }
}

#[test]
fn the_side_is_probed_at_every_level_up_to_the_head() {
    // A thin band of solid ahead, from 0.9 m to 1.1 m: only the level at 1 m meets it.
    let terrain = solid((0.1, -3.0, 0.9), (3.0, 3.0, 1.1));

    let contact = pressed_against(&terrain, at(0.0, 0.0, 0.0), body(), heading(1.0, 0.0))
        .expect("the side meets the band")
        .contact;

    assert!(
        (contact.at.z.metres() - 1.0).abs() < 1e-9,
        "met at the 1 m level, not {}",
        contact.at.z.metres()
    );
}

#[test]
fn of_a_level_the_point_most_ahead_is_pressed() {
    // Solid all round from 0.25 m to 3 m: every point of the side's lowest level meets it.
    let terrain = solid((-3.0, -3.0, 0.25), (3.0, 3.0, 3.0));
    let feet = at(0.0, 0.0, 0.0);

    for ((x, y), (ahead_x, ahead_y)) in [((0.0, 1.0), (0.0, 0.25)), ((1.0, 0.0), (0.25, 0.0))] {
        let contact = pressed_against(&terrain, feet, body(), heading(x, y))
            .expect("the side meets solid")
            .contact;
        let found = (contact.at.x.metres(), contact.at.y.metres());
        assert!(
            (found.0 - ahead_x).abs() < 1e-9 && (found.1 - ahead_y).abs() < 1e-9,
            "heading ({x}, {y}), pressed at {found:?}, not ({ahead_x}, {ahead_y})"
        );
    }
}

#[test]
fn a_flat_wall_lies_straight_ahead_whatever_the_heading() {
    // A wall whose face is at x = 0.2 m: the points at 0 and plus or minus a sixteenth of a
    // turn reach it, symmetric about +x.
    let terrain = solid((0.2, -3.0, 0.0), (3.0, 3.0, 3.0));

    for (x, y) in [(1.0, 0.0), (1.0, 1.0), (1.0, -0.3)] {
        let into = pressed_against(&terrain, at(0.0, 0.0, 0.0), body(), heading(x, y))
            .expect("the side meets the wall")
            .into
            .expect("the wall lies one way");
        assert!(
            (into.x() - 1.0).abs() < 1e-9 && into.y().abs() < 1e-9 && into.z().abs() < 1e-12,
            "heading ({x}, {y}): into the wall is {into:?}, not +x"
        );
    }
}

#[test]
fn solid_all_round_lies_no_one_way() {
    let terrain = solid((-3.0, -3.0, 0.25), (3.0, 3.0, 3.0));

    let pressing = pressed_against(&terrain, at(0.0, 0.0, 0.0), body(), heading(1.0, 0.0))
        .expect("the side meets solid");

    assert_eq!(pressing.into, None, "every way cancels out");
}

#[test]
fn a_wall_to_the_north_lies_north() {
    let terrain = solid((-3.0, 0.2, 0.0), (3.0, 3.0, 3.0));

    let into = pressed_against(&terrain, at(0.0, 0.0, 0.0), body(), heading(1.0, 1.0))
        .expect("the side meets the wall")
        .into
        .expect("the wall lies one way");
    assert!(
        into.x().abs() < 1e-9 && (into.y() - 1.0).abs() < 1e-9,
        "into the wall is {into:?}, not +y"
    );
}

#[test]
fn of_a_level_the_point_most_ahead_along_a_slant_is_pressed() {
    // Heading (0.6, 0.8), 53° round: of the sixteen points, the one at 45° is most ahead.
    let terrain = solid((-3.0, -3.0, 0.25), (3.0, 3.0, 3.0));
    let half = std::f64::consts::FRAC_1_SQRT_2 * 0.25;

    let contact = pressed_against(&terrain, at(0.0, 0.0, 0.0), body(), heading(0.6, 0.8))
        .expect("the side meets solid")
        .contact;
    let found = (contact.at.x.metres(), contact.at.y.metres());
    assert!(
        (found.0 - half).abs() < 1e-9 && (found.1 - half).abs() < 1e-9,
        "pressed at {found:?}, not the point at 45°"
    );
}

// Answers to #207's mutants: what a body in the air overlaps, and the way out.

/// A wall east of x 2 m, from the floor to 3 m up.
fn wall() -> Terrain {
    solid((2.0, -3.0, 0.0), (3.0, 3.0, 3.0))
}

#[test]
fn a_body_in_the_air_near_a_wall_but_not_at_it_is_clear() {
    assert!(
        clear_in_air(&wall(), at(1.7, 0.0, 1.0), body()),
        "0.3 m off, its rim short of it"
    );
    assert!(
        !clear_in_air(&wall(), at(1.8, 0.0, 1.0), body()),
        "0.2 m off, its rim in it"
    );
}

#[test]
fn the_way_out_of_a_wall_is_away_from_it() {
    let out = way_out_in_air(&wall(), at(1.8, 0.0, 1.0), body()).expect("it overlaps the wall");

    assert!(out.x() < -0.99 && out.y().abs() < 1e-9, "west: {out:?}");
    assert!(
        way_out_in_air(&wall(), at(1.0, 0.0, 1.0), body()).is_none(),
        "clear, no way out"
    );
}
