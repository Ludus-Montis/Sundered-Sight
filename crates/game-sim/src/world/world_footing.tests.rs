use super::{BodyExtent, Terrain, fit_at};
use crate::{
    materials::test_table::soil,
    spatial::{WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};

fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).expect("test value is a valid coordinate")
}

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a valid distance")
}

/// A body 1.8 m tall that steps up or down 0.5 m.
fn body() -> BodyExtent {
    BodyExtent {
        height: distance(1.8),
        step_height: distance(0.5),
        radius: distance(0.25),
    }
}

/// Terrain with a 0.25 m grid and a floor whose top is at 0 m, plus a layer from `bottom` up
/// to `top` when given. Every surface lies on a grid point, so elevations are exact.
fn terrain_with(layer: Option<(f64, f64)>) -> Terrain {
    let mut terrain = Terrain::new(distance(0.25)).expect("test spacing is valid");
    let mut fill = |bottom, top| {
        let region = WorldBounds::new(at(-10.0, -10.0, bottom), at(10.0, 10.0, top))
            .expect("test bounds are ordered");
        terrain
            .fill(region, soil())
            .expect("test fills have volume");
    };
    fill(-1.0, 0.0);
    if let Some((bottom, top)) = layer {
        fill(bottom, top);
    }
    terrain
}

#[test]
fn a_body_just_above_the_ground_fits_on_it() {
    let terrain = terrain_with(None);

    assert_eq!(
        fit_at(&terrain, at(1.0, 2.0, 0.3), body()),
        Some(at(1.0, 2.0, 0.0))
    );
}

#[test]
fn a_body_just_below_the_ground_rises_onto_it() {
    let terrain = terrain_with(None);

    assert_eq!(
        fit_at(&terrain, at(1.0, 2.0, -0.3), body()),
        Some(at(1.0, 2.0, 0.0))
    );
}

#[test]
fn ground_out_of_reach_gives_nowhere_to_fit() {
    let terrain = terrain_with(None);

    assert_eq!(fit_at(&terrain, at(0.0, 0.0, 1.0), body()), None);
}

#[test]
fn a_ceiling_lower_than_the_body_gives_nowhere_to_fit() {
    // The floor is in reach, but a layer from 1 m is below a 1.8 m head.
    let terrain = terrain_with(Some((1.0, 1.5)));

    assert_eq!(fit_at(&terrain, at(0.0, 0.0, 0.2), body()), None);
}

#[test]
fn a_ceiling_higher_than_the_body_leaves_room_to_fit() {
    let terrain = terrain_with(Some((2.5, 3.0)));

    assert_eq!(
        fit_at(&terrain, at(0.0, 0.0, 0.2), body()),
        Some(at(0.0, 0.0, 0.0))
    );
}
