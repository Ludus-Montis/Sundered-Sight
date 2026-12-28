//! Spec 0006, 3a.4 R3: regions are fixed cubes of space (`specs/0006-the-split.md`).
//!
//! Written before the implementation. A region is 16 samples a side at 0.25 m: 4 m. Every
//! expected value is a multiple of 0.25 m, exactly representable.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use form::{APRON, RegionIndex, SAMPLES_PER_SIDE, sample_spacing};
use quantities::spatial::{WorldBounds, WorldCoordinate, WorldDistance, WorldPosition};

fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).expect("test value is a coordinate")
}

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn bounds(min: (f64, f64, f64), max: (f64, f64, f64)) -> WorldBounds {
    WorldBounds::new(at(min.0, min.1, min.2), at(max.0, max.1, max.2))
        .expect("test bounds are ordered")
}

fn region(x: i64, y: i64, z: i64) -> RegionIndex {
    RegionIndex { x, y, z }
}

#[test]
fn a_region_is_sixteen_samples_of_a_quarter_metre_with_a_two_sample_apron() {
    assert_eq!(SAMPLES_PER_SIDE, 16);
    assert_eq!(APRON, 2);
    assert_eq!(
        sample_spacing(),
        WorldDistance::from_metres(0.25).expect("test value is a distance")
    );
}

#[test]
fn a_region_owns_four_metres_a_side() {
    let containing = |x, y, z| RegionIndex::containing(at(x, y, z));
    assert_eq!(containing(0.0, 0.0, 0.0), region(0, 0, 0));
    assert_eq!(containing(3.9, 3.9, 3.9), region(0, 0, 0), "up to 4 m");
    assert_eq!(
        containing(4.0, 0.0, 0.0),
        region(1, 0, 0),
        "4 m starts the next"
    );
    assert_eq!(
        containing(-0.1, 0.0, 0.0),
        region(-1, 0, 0),
        "below 0 is region -1"
    );
    assert_eq!(containing(0.0, -4.0, 0.0), region(0, -1, 0));
    assert_eq!(containing(0.0, 0.0, -4.25), region(0, 0, -2));
}

#[test]
fn a_region_is_sampled_with_a_two_sample_apron() {
    assert_eq!(
        region(0, 0, 0).sampled_bounds(),
        Ok(bounds((-0.5, -0.5, -0.5), (4.25, 4.25, 4.25)))
    );
    assert_eq!(
        region(1, -1, 0).sampled_bounds(),
        Ok(bounds((3.5, -4.5, -0.5), (8.25, 0.25, 4.25)))
    );
}

#[test]
fn covering_lists_every_region_the_bounds_meet() {
    // Spec 0003's room: its far edge at y = 8 m starts the third row of regions.
    let room = bounds((0.0, 0.0, -0.5), (10.0, 8.0, 2.0));
    let mut expected = Vec::new();
    for x in 0..=2 {
        for y in 0..=2 {
            for z in -1..=0 {
                expected.push(region(x, y, z));
            }
        }
    }

    assert_eq!(RegionIndex::covering(room), expected);
}

#[test]
fn bounds_within_one_region_are_covered_by_it_alone() {
    let inside = bounds((0.5, 0.5, 0.5), (1.0, 1.0, 1.0));
    assert_eq!(RegionIndex::covering(inside), [region(0, 0, 0)]);
}
