use super::{BoundsError, WorldBounds};
use crate::spatial::{WorldCoordinate, WorldPosition};

fn coordinate(m: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(m).expect("test value is a valid coordinate")
}

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn unit_cube() -> WorldBounds {
    WorldBounds::new(at(0.0, 0.0, 0.0), at(1.0, 1.0, 1.0)).expect("test bounds are ordered")
}

#[test]
fn new_rejects_inversion_on_each_axis_alone() {
    let max = at(1.0, 1.0, 1.0);

    for min in [at(2.0, 0.0, 0.0), at(0.0, 2.0, 0.0), at(0.0, 0.0, 2.0)] {
        assert_eq!(
            WorldBounds::new(min, max),
            Err(BoundsError::Inverted),
            "{min:?}"
        );
    }
}

#[test]
fn new_accepts_identical_corners() {
    let point = at(3.0, -3.0, 0.5);

    assert!(WorldBounds::new(point, point).is_ok());
}

#[test]
fn identical_corners_contain_not_even_that_corner() {
    let point = at(3.0, -3.0, 0.5);
    let empty = WorldBounds::new(point, point).expect("identical corners are ordered");

    assert!(!empty.contains(point));
}

#[test]
fn min_and_max_return_the_corners_given() {
    let (min, max) = (at(-1.0, -2.0, -3.0), at(4.0, 5.0, 6.0));
    let bounds = WorldBounds::new(min, max).expect("test bounds are ordered");

    assert_eq!(bounds.min(), min);
    assert_eq!(bounds.max(), max);
}

#[test]
fn max_corner_is_never_contained() {
    let bounds = unit_cube();

    assert!(!bounds.contains(bounds.max()));
}

#[test]
fn just_below_max_is_contained() {
    let below = 1.0_f64.next_down();

    assert!(unit_cube().contains(at(below, below, below)));
}

#[test]
fn just_below_min_is_not_contained() {
    let below = (0.0_f64).next_down();

    assert!(!unit_cube().contains(at(below, 0.5, 0.5)));
}

#[test]
fn adjacent_bounds_share_no_point_and_leave_no_gap() {
    let left = WorldBounds::new(at(0.0, 0.0, 0.0), at(1.0, 1.0, 1.0)).expect("ordered");
    let right = WorldBounds::new(at(1.0, 0.0, 0.0), at(2.0, 1.0, 1.0)).expect("ordered");

    let seam = at(1.0, 0.5, 0.5);
    let before_seam = at(1.0_f64.next_down(), 0.5, 0.5);

    assert!(!left.contains(seam) && right.contains(seam));
    assert!(left.contains(before_seam) && !right.contains(before_seam));
}

#[test]
fn axis_contains_is_half_open() {
    let (min, max) = (coordinate(-1.0), coordinate(1.0));

    assert!(WorldBounds::axis_contains(min, max, coordinate(-1.0)));
    assert!(WorldBounds::axis_contains(min, max, coordinate(0.0)));
    assert!(!WorldBounds::axis_contains(min, max, coordinate(1.0)));
    assert!(!WorldBounds::axis_contains(min, max, coordinate(-1.5)));
}

#[test]
fn axis_contains_nothing_when_min_equals_max() {
    let edge = coordinate(2.0);

    assert!(!WorldBounds::axis_contains(edge, edge, edge));
}

// Signed distance to the box's surface, moved from game-sim's box distance.

fn two_metre_box() -> WorldBounds {
    WorldBounds::new(at(0.0, 0.0, 0.0), at(2.0, 2.0, 2.0)).expect("test bounds are ordered")
}

fn distance_to_box(x: f64, y: f64, z: f64) -> f64 {
    two_metre_box().signed_distance_to(at(x, y, z)).metres()
}

#[test]
fn the_centre_is_inside_by_the_distance_to_every_face() {
    assert!((distance_to_box(1.0, 1.0, 1.0) + 1.0).abs() < 1e-12);
}

#[test]
fn off_a_corner_the_distance_is_to_the_corner() {
    let distance = distance_to_box(3.0, 3.0, 3.0);
    assert!(
        (distance - 3.0_f64.sqrt()).abs() < 1e-12,
        "expected about \u{221a}3, got {distance}"
    );
}
