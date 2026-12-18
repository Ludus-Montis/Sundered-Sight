use super::WorldPosition;
use crate::spatial::{WorldCoordinate, WorldDistance};

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let coordinate = |m| WorldCoordinate::from_metres(m).expect("test value is a valid coordinate");
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

#[test]
fn new_does_not_swap_axes() {
    let position = at(1.0, 2.0, 3.0);

    assert_eq!(position, at(1.0, 2.0, 3.0));
    assert_ne!(position, at(3.0, 2.0, 1.0));
    assert_ne!(position, at(2.0, 1.0, 3.0));
    assert_ne!(position, at(1.0, 3.0, 2.0));
}

#[test]
fn distance_to_is_the_same_as_between() {
    let a = at(-2.0, 0.5, 6.0);
    let b = at(1.0, -3.5, 6.0);

    assert_eq!(a.distance_to(b), WorldDistance::between(a, b));
}

#[test]
fn zeros_of_either_sign_are_the_same_place() {
    assert_eq!(at(-0.0, -0.0, -0.0), at(0.0, 0.0, 0.0));
}
