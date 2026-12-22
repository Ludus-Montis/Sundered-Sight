#![expect(
    clippy::float_cmp,
    reason = "expected values are exactly representable and the arithmetic is exact"
)]

use super::{GridIndex, GridSpacing, axis_metres};
use crate::spatial::{Point, WorldDistance};

fn spacing(metres: f64) -> GridSpacing {
    let distance = WorldDistance::from_metres(metres).expect("test value is a valid distance");
    GridSpacing::new(distance).expect("test value is a valid spacing")
}

#[test]
fn offset_steps_along_each_axis_independently() {
    let origin = GridIndex::new(0, 0, 0);

    assert_eq!(origin.offset(1, 0, 0), GridIndex::new(1, 0, 0));
    assert_eq!(origin.offset(0, -2, 0), GridIndex::new(0, -2, 0));
    assert_eq!(origin.offset(0, 0, 3), GridIndex::new(0, 0, 3));
}

#[test]
fn offset_adds_to_where_the_index_already_is() {
    assert_eq!(
        GridIndex::new(4, -5, 6).offset(-1, 1, -1),
        GridIndex::new(3, -4, 5)
    );
}

#[test]
fn z_reads_back_the_height_alone() {
    assert_eq!(GridIndex::new(7, 8, -9).z(), -9);
}

#[test]
fn axis_metres_scales_the_index_by_the_spacing() {
    assert_eq!(axis_metres(3, spacing(0.5)), 1.5);
    assert_eq!(axis_metres(-3, spacing(0.5)), -1.5);
    assert_eq!(axis_metres(0, spacing(0.5)), 0.0);
}

#[test]
fn point_places_each_axis_without_swapping_them() {
    let point = GridIndex::new(1, -2, 3).point(spacing(0.5));

    assert_eq!(
        point,
        Point {
            x: 0.5,
            y: -1.0,
            z: 1.5
        }
    );
}

#[test]
fn indices_order_by_x_then_y_then_z() {
    // `Grid::stored_heights` relies on one column's samples being contiguous in a
    // `BTreeMap`, which needs x and y to outrank z.
    assert!(GridIndex::new(0, 0, 100) < GridIndex::new(0, 1, -100));
    assert!(GridIndex::new(0, 100, 100) < GridIndex::new(1, -100, -100));
}
