use super::{
    GridSpacing, Point, WorldBounds, WorldCoordinate, WorldDistance, box_signed_distance,
    index_below,
};
use crate::spatial::WorldPosition;

fn index_of(coordinate: f64, spacing: f64) -> i64 {
    let coordinate =
        WorldCoordinate::from_metres(coordinate).expect("test value is a valid coordinate");
    let world_distance =
        WorldDistance::from_metres(spacing).expect("test value is a valid distance");
    let spacing = GridSpacing::new(world_distance).expect("test value is a valid spacing");
    index_below(coordinate, spacing)
}

#[test]
fn a_coordinate_between_samples_gives_the_sample_below() {
    assert_eq!(index_of(2.5, 1.0), 2);
}

#[test]
fn a_coordinate_exactly_on_a_sample_gives_that_sample() {
    assert_eq!(index_of(2.0, 1.0), 2);
}

#[test]
fn a_negative_coordinate_between_samples_floors_rather_than_truncates() {
    assert_eq!(index_of(-0.5, 1.0), -1);
}

#[test]
fn a_negative_coordinate_exactly_on_a_sample_gives_that_sample() {
    assert_eq!(index_of(-1.0, 1.0), -1);
}

#[test]
fn a_fractional_spacing_divides_the_coordinate() {
    assert_eq!(index_of(0.3, 0.25), 1);
}

#[test]
fn the_world_limit_at_fine_spacing_needs_more_than_i32() {
    let index = index_of(WorldCoordinate::LIMIT_METRES, 0.25);

    assert_eq!(index, 4_000_000_000);
    assert!(index > i64::from(i32::MAX));
}

fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).expect("test value is a valid coordinate")
}

/// The box from (0, 0, 0) to (2, 2, 2).
fn two_metre_box() -> WorldBounds {
    let at = |m| WorldPosition::new(coordinate(m), coordinate(m), coordinate(m));
    WorldBounds::new(at(0.0), at(2.0)).expect("test bounds are ordered")
}

fn distance_to_box(x: f64, y: f64, z: f64) -> f64 {
    box_signed_distance(Point { x, y, z }, two_metre_box())
}

#[expect(
    clippy::float_cmp,
    reason = "these expectations are exactly representable and the arithmetic is exact"
)]
fn assert_exact(actual: f64, expected: f64) {
    assert_eq!(actual, expected);
}

#[test]
fn the_centre_is_inside_by_the_distance_to_every_face() {
    assert_exact(distance_to_box(1.0, 1.0, 1.0), -1.0);
}

#[test]
fn inside_the_nearest_face_decides_the_distance() {
    assert_exact(distance_to_box(1.0, 1.0, 1.5), -0.5);
}

#[test]
fn above_the_top_face_is_outside_by_the_gap() {
    assert_exact(distance_to_box(1.0, 1.0, 2.5), 0.5);
}

#[test]
fn a_point_on_a_face_is_at_zero() {
    assert_exact(distance_to_box(1.0, 1.0, 2.0), 0.0);
}

#[test]
fn off_an_edge_the_distance_is_to_the_edge() {
    assert_exact(distance_to_box(-3.0, -4.0, 1.0), 5.0);
}

#[test]
fn off_a_corner_the_distance_is_to_the_corner() {
    let distance = distance_to_box(3.0, 3.0, 3.0);

    assert!(
        (distance - 3.0_f64.sqrt()).abs() < 1e-12,
        "expected about \u{221a}3, got {distance}"
    );
}
