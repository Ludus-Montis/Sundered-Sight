use quantities::spatial::WorldCoordinate;

use super::*;

#[test]
fn the_worlds_axes_turn_into_bevys() {
    assert_eq!(bevy_axes([1.0, 2.0, 3.0]), [1.0, 3.0, -2.0]);
}

#[test]
fn a_world_position_is_placed_in_bevys_axes() {
    let c = |m| WorldCoordinate::from_metres(m).expect("a coordinate");
    let at = WorldPosition::new(c(2.5), c(4.0), c(0.5));
    assert_eq!(bevy_position(at), Vec3::new(2.5, 0.5, -4.0));
}

#[test]
fn a_picked_point_is_placed_back_in_the_world() {
    let c = |m| WorldCoordinate::from_metres(m).expect("a coordinate");
    let at = WorldPosition::new(c(2.5), c(4.0), c(0.5));
    assert_eq!(world_position(bevy_position(at)), Some(at));
}
