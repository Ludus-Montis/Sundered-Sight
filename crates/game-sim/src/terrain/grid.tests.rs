use super::{GridSpacing, WorldCoordinate, WorldDistance, index_below};

fn index_below(coordinate: f64, spacing: f64) -> i64 {
    let coordinate =
        WorldCoordinate::from_metres(coordinate).expect("test value is a valid coordinate");
    let world_distance =
        WorldDistance::from_metres(spacing).expect("test value is a valid distance");
    let spacing = GridSpacing::new(world_distance).expect("test value is a valid spacing");
    index_below(coordinate, spacing)
}

#[test]
fn a_coordinate_between_samples_gives_the_sample_below() {
    assert_eq!(index_below(2.5, 1.0), 2);
}

#[test]
fn a_coordinate_exactly_on_a_sample_gives_that_sample() {
    assert_eq!(index_below(2.0, 1.0), 2);
}

#[test]
fn a_negative_coordinate_between_samples_floors_rather_than_truncates() {
    assert_eq!(index_below(-0.5, 1.0), -1);
}

#[test]
fn a_negative_coordinate_exactly_on_a_sample_gives_that_sample() {
    assert_eq!(index_below(-1.0, 1.0), -1);
}

#[test]
fn a_fractional_spacing_divides_the_coordinate() {
    assert_eq!(index_below(0.3, 0.25), 1);
}

#[test]
fn the_world_limit_at_fine_spacing_needs_more_than_i32() {
    let index = index_below(WorldCoordinate::LIMIT_METRES, 0.25);

    assert_eq!(index, 4_000_000_000);
    assert!(index > i64::from(i32::MAX));
}
