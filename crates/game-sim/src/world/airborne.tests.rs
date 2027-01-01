use super::{clear_of, sideways};
use crate::{
    materials::test_table::soil,
    motion::Velocity,
    spatial::{WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
    terrain::Terrain,
    world::BodyExtent,
};

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let c = |m| WorldCoordinate::from_metres(m).expect("test value is a coordinate");
    WorldPosition::new(c(x), c(y), c(z))
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a distance")
}

fn body() -> BodyExtent {
    BodyExtent {
        height: distance(1.8),
        step_height: distance(0.5),
        radius: distance(0.25),
    }
}

/// A wall east of x 2 m, from the floor to 3 m up, on a 0.25 m grid.
fn wall() -> Terrain {
    let mut terrain = Terrain::new(distance(0.25)).expect("test spacing is valid");
    let bounds = WorldBounds::new(at(2.0, -3.0, 0.0), at(3.0, 3.0, 3.0)).expect("ordered");
    terrain
        .fill(bounds, soil())
        .expect("test fills have volume");
    terrain
}

// Answers to #198's and #207's mutants.

#[test]
fn a_body_in_the_air_slides_along_a_wall_by_the_part_of_its_travel_along_it() {
    // A tick at (1.5, 1.5) m/s is 0.05 m each way; into the wall east, only its north part goes.
    let velocity = Velocity::from_metres_per_second(1.5, 1.5, 0.0).expect("a velocity");

    let (slid, pressed) = sideways(&wall(), at(1.75, 0.0, 1.0), body(), velocity);

    assert!(pressed.is_some(), "it met the wall");
    assert!(
        (slid.x.metres() - 1.75).abs() < 1e-9,
        "no nearer the wall: {slid:?}"
    );
    assert!(
        (slid.y.metres() - 0.05).abs() < 1e-9,
        "on north by 0.05 m: {slid:?}"
    );
}

#[test]
fn a_body_in_a_wall_is_stepped_out_by_the_first_eighth_of_its_radius_that_clears_it() {
    // At x 1.8 m its rim is 0.05 m into the wall: two eighths of its radius, 0.0625 m, clear it.
    let cleared = clear_of(&wall(), at(1.8, 0.0, 1.0), body());

    assert!(
        (cleared.x.metres() - (1.8 - 2.0 * 0.25 / 8.0)).abs() < 1e-9,
        "{cleared:?}"
    );
    assert!(cleared.y.metres().abs() < 1e-9 && (cleared.z.metres() - 1.0).abs() < 1e-9);
}

#[test]
fn a_body_clear_of_walls_is_left_where_it_is() {
    assert_eq!(
        clear_of(&wall(), at(1.0, 0.0, 1.0), body()),
        at(1.0, 0.0, 1.0)
    );
}

#[test]
fn a_body_in_a_wall_to_the_north_is_stepped_out_south() {
    let mut terrain = Terrain::new(distance(0.25)).expect("test spacing is valid");
    let bounds = WorldBounds::new(at(-3.0, 2.0, 0.0), at(3.0, 3.0, 3.0)).expect("ordered");
    terrain
        .fill(bounds, soil())
        .expect("test fills have volume");

    let cleared = clear_of(&terrain, at(0.0, 1.8, 1.0), body());

    assert!(
        (cleared.y.metres() - (1.8 - 2.0 * 0.25 / 8.0)).abs() < 1e-9,
        "{cleared:?}"
    );
    assert!(cleared.x.metres().abs() < 1e-9);
}
