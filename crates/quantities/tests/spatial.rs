//! Spec 0001: continuous spatial primitives (`specs/0001-spatial-primitives.md`).
//! Also spec 0006: (3a.1) R2, raising an elevation; (3a.3) R8, progress from one position
//! toward another; (3a.4) R2, a signed distance to a surface (`specs/0006-the-split.md`).
//!
//! Written before the implementation. Sections follow the spec's requirements (R1–R5).
//! Every expected value is exactly representable in f64 (halves, quarters, whole numbers,
//! perfect squares), so exact comparison is the right check here.
#![expect(
    clippy::float_cmp,
    reason = "expected values are chosen to be exactly representable"
)]
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use quantities::progress::Progress;
use quantities::spatial::{
    BoundsError, CoordinateError, DistanceError, SurfaceDistance, WorldBounds, WorldCoordinate,
    WorldDistance, WorldPosition,
};

const LIMIT: f64 = WorldCoordinate::LIMIT_METRES;

fn coordinate(value: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(value).expect("test value is a valid coordinate")
}

fn distance(value: f64) -> WorldDistance {
    WorldDistance::from_metres(value).expect("test value is a valid distance")
}

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn bounds(min: (f64, f64, f64), max: (f64, f64, f64)) -> WorldBounds {
    WorldBounds::new(at(min.0, min.1, min.2), at(max.0, max.1, max.2))
        .expect("test bounds are ordered")
}

// R1: A world coordinate is a signed, finite place on one axis, within the world limit.

#[test]
fn coordinate_keeps_fractional_metres() {
    assert_eq!(coordinate(2.75).metres(), 2.75);
}

#[test]
fn coordinate_keeps_negative_metres() {
    assert_eq!(coordinate(-3.5).metres(), -3.5);
}

#[test]
fn coordinate_rejects_nan() {
    assert_eq!(
        WorldCoordinate::from_metres(f64::NAN),
        Err(CoordinateError::NotFinite)
    );
}

#[test]
fn coordinate_rejects_infinities() {
    assert_eq!(
        WorldCoordinate::from_metres(f64::INFINITY),
        Err(CoordinateError::NotFinite)
    );
    assert_eq!(
        WorldCoordinate::from_metres(f64::NEG_INFINITY),
        Err(CoordinateError::NotFinite)
    );
}

#[test]
fn coordinate_accepts_the_world_limit() {
    assert_eq!(coordinate(LIMIT).metres(), LIMIT);
    assert_eq!(coordinate(-LIMIT).metres(), -LIMIT);
}

#[test]
fn coordinate_rejects_beyond_the_world_limit() {
    assert_eq!(
        WorldCoordinate::from_metres(LIMIT * 2.0),
        Err(CoordinateError::OutOfRange)
    );
    assert_eq!(
        WorldCoordinate::from_metres(-LIMIT * 2.0),
        Err(CoordinateError::OutOfRange)
    );
}

#[test]
fn coordinates_equal_by_metres() {
    assert_eq!(coordinate(1.25), coordinate(1.25));
    assert_ne!(coordinate(1.25), coordinate(1.5));
}

#[test]
fn coordinates_order_by_metres() {
    assert!(coordinate(-1.0) < coordinate(0.5));
    assert!(coordinate(0.5) < coordinate(0.75));
}

#[test]
fn coordinate_normalises_negative_zero() {
    assert!(coordinate(-0.0).metres().is_sign_positive());
}

// R2: A world distance is a finite length, never negative.

#[test]
fn distance_keeps_metres() {
    assert_eq!(distance(2.75).metres(), 2.75);
}

#[test]
fn whole_centimetres_are_a_distance_even_in_a_constant() {
    const HALF_A_METRE: WorldDistance = WorldDistance::from_centimetres(50);
    assert_eq!(HALF_A_METRE, distance(0.5));
    assert_eq!(WorldDistance::from_centimetres(0), WorldDistance::ZERO);
    assert_eq!(WorldDistance::from_centimetres(250), distance(2.5));
}

#[test]
fn zero_is_a_distance() {
    assert_eq!(distance(0.0).metres(), 0.0);
}

#[test]
fn distance_rejects_negative_metres() {
    assert_eq!(
        WorldDistance::from_metres(-0.5),
        Err(DistanceError::Negative)
    );
}

#[test]
fn distance_rejects_non_finite_metres() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            WorldDistance::from_metres(value),
            Err(DistanceError::NotFinite),
            "{value}"
        );
    }
}

#[test]
fn distance_normalises_negative_zero() {
    assert!(distance(-0.0).metres().is_sign_positive());
}

#[test]
fn distances_order_by_metres() {
    assert!(distance(0.5) < distance(0.75));
    assert!(distance(0.0) < distance(0.5));
}

// R3: A world position is continuous X, Y and physical elevation Z.

#[test]
fn position_keeps_each_axis() {
    let position = at(-1.5, 2.25, -0.125);

    assert_eq!(position.x, coordinate(-1.5));
    assert_eq!(position.y, coordinate(2.25));
    assert_eq!(position.z, coordinate(-0.125));
}

#[test]
fn positions_equal_on_all_axes() {
    assert_eq!(at(0.5, -2.0, 3.0), at(0.5, -2.0, 3.0));
    assert_ne!(at(0.5, -2.0, 3.0), at(0.75, -2.0, 3.0));
    assert_ne!(at(0.5, -2.0, 3.0), at(0.5, 2.0, 3.0));
}

#[test]
fn elevation_alone_makes_a_different_place() {
    assert_ne!(at(4.0, 4.0, 0.0), at(4.0, 4.0, 2.0));
}

// R4: Distance is the straight line through 3D space, and always succeeds.

#[test]
fn distance_to_itself_is_zero() {
    let position = at(7.5, -3.25, 1.0);

    assert_eq!(position.distance_to(position), distance(0.0));
}

#[test]
fn distance_in_the_horizontal_plane() {
    assert_eq!(
        at(0.0, 0.0, 0.0).distance_to(at(3.0, 4.0, 0.0)),
        distance(5.0)
    );
}

#[test]
fn distance_includes_elevation() {
    assert_eq!(
        at(0.0, 0.0, 0.0).distance_to(at(1.0, 2.0, 2.0)),
        distance(3.0)
    );
}

#[test]
fn distance_across_negative_coordinates() {
    assert_eq!(
        at(-1.5, 0.0, 0.0).distance_to(at(1.5, 0.0, 0.0)),
        distance(3.0)
    );
    assert_eq!(
        at(-1.0, -2.0, -2.0).distance_to(at(0.0, 0.0, 0.0)),
        distance(3.0)
    );
}

#[test]
fn distance_is_symmetric() {
    let a = at(2.5, -1.0, 7.0);
    let b = at(-3.0, 4.25, 0.5);

    assert_eq!(a.distance_to(b), b.distance_to(a));
}

#[test]
fn distance_between_world_extremes_is_finite() {
    let across = at(-LIMIT, -LIMIT, -LIMIT).distance_to(at(LIMIT, LIMIT, LIMIT));

    assert!(across.metres().is_finite());
    assert!(across.metres() > LIMIT);
}

// R5: Bounds are an axis-aligned box, min inclusive, max exclusive.

#[test]
fn bounds_accept_ordered_corners() {
    assert!(WorldBounds::new(at(-1.0, -1.0, -1.0), at(1.0, 1.0, 1.0)).is_ok());
}

#[test]
fn bounds_reject_inverted_corners() {
    let inverted_on_z = WorldBounds::new(at(0.0, 0.0, 5.0), at(10.0, 10.0, 1.0));

    assert_eq!(inverted_on_z, Err(BoundsError::Inverted));
}

#[test]
fn bounds_contain_an_interior_point() {
    let region = bounds((0.0, 0.0, 0.0), (10.0, 10.0, 10.0));

    assert!(region.contains(at(2.5, 7.25, 0.5)));
}

#[test]
fn bounds_min_is_inclusive_max_is_exclusive() {
    let region = bounds((0.0, 0.0, 0.0), (10.0, 10.0, 10.0));

    assert!(region.contains(at(0.0, 0.0, 0.0)));
    assert!(!region.contains(at(10.0, 5.0, 5.0)));
    assert!(!region.contains(at(5.0, 10.0, 5.0)));
    assert!(!region.contains(at(5.0, 5.0, 10.0)));
}

#[test]
fn bounds_exclude_points_outside_any_axis() {
    let region = bounds((0.0, 0.0, 0.0), (10.0, 10.0, 10.0));

    assert!(!region.contains(at(-0.5, 5.0, 5.0)));
    assert!(!region.contains(at(5.0, -0.5, 5.0)));
    assert!(!region.contains(at(5.0, 5.0, -0.5)));
    assert!(!region.contains(at(12.0, 5.0, 5.0)));
}

#[test]
fn bounds_work_in_negative_space() {
    let region = bounds((-20.0, -20.0, -20.0), (-10.0, -10.0, -10.0));

    assert!(region.contains(at(-15.5, -10.25, -20.0)));
    assert!(!region.contains(at(-10.0, -15.0, -15.0)));
    assert!(!region.contains(at(15.0, 15.0, 15.0)));
}

#[test]
fn bounds_of_zero_thickness_contain_nothing() {
    let flat = bounds((0.0, 0.0, 3.0), (10.0, 10.0, 3.0));

    assert!(!flat.contains(at(5.0, 5.0, 3.0)));
}

// R6 (spec 0002): Bounds report their corners, for terrain to fill them.

#[test]
fn bounds_report_their_corners() {
    let region = bounds((-1.5, 0.0, 2.25), (4.0, 8.5, 3.0));

    assert_eq!(region.min(), at(-1.5, 0.0, 2.25));
    assert_eq!(region.max(), at(4.0, 8.5, 3.0));
}

// R2 (spec 0006, 3a.1): An elevation is raised by a distance, never past the world limit.

#[test]
fn raising_a_coordinate_adds_the_distance() {
    assert_eq!(
        coordinate(1.25).raise_by(distance(0.5)),
        Ok(coordinate(1.75))
    );
    assert_eq!(
        coordinate(-1.5).raise_by(distance(2.25)),
        Ok(coordinate(0.75))
    );
}

#[test]
fn raising_by_zero_changes_nothing() {
    assert_eq!(
        coordinate(-3.5).raise_by(distance(0.0)),
        Ok(coordinate(-3.5))
    );
}

#[test]
fn raising_onto_the_world_limit_is_allowed() {
    assert_eq!(
        coordinate(LIMIT - 1.0).raise_by(distance(1.0)),
        Ok(coordinate(LIMIT))
    );
}

#[test]
fn raising_past_the_world_limit_fails() {
    assert_eq!(
        coordinate(LIMIT - 1.0).raise_by(distance(2.0)),
        Err(CoordinateError::OutOfRange)
    );
}

// Spec 0006, 3a.4 R2: lowering a coordinate, first needed by sight growing the terrain's extent
// by one sample on its low side (3a.1 said `lower_by` would arrive with the first lowering).

#[test]
fn lowering_a_coordinate_subtracts_the_distance() {
    assert_eq!(
        coordinate(1.75).lower_by(distance(0.5)),
        Ok(coordinate(1.25))
    );
    assert_eq!(
        coordinate(0.75).lower_by(distance(2.25)),
        Ok(coordinate(-1.5))
    );
}

#[test]
fn lowering_by_zero_changes_nothing() {
    assert_eq!(
        coordinate(-3.5).lower_by(distance(0.0)),
        Ok(coordinate(-3.5))
    );
}

#[test]
fn lowering_onto_the_world_limit_is_allowed() {
    assert_eq!(
        coordinate(1.0 - LIMIT).lower_by(distance(1.0)),
        Ok(coordinate(-LIMIT))
    );
}

#[test]
fn lowering_past_the_world_limit_fails() {
    assert_eq!(
        coordinate(1.0 - LIMIT).lower_by(distance(2.0)),
        Err(CoordinateError::OutOfRange)
    );
}

// R8 (spec 0006, 3a.3): Progress from one position toward another.

fn progress(value: f64) -> Progress {
    Progress::new(value).expect("test value is progress")
}

#[test]
fn toward_goes_that_far_along_the_way() {
    assert_eq!(
        at(1.0, 2.0, 0.0).toward(at(3.0, -2.0, 1.0), progress(0.25)),
        at(1.5, 1.0, 0.25)
    );
    assert_eq!(
        at(-4.0, -1.0, -2.0).toward(at(-2.0, -3.0, -2.0), progress(0.5)),
        at(-3.0, -2.0, -2.0)
    );
}

#[test]
fn toward_at_zero_and_one_gives_the_ends() {
    let (from, to) = (at(1.0, 2.0, 0.5), at(-3.0, 4.0, 2.5));

    assert_eq!(from.toward(to, Progress::NONE), from);
    assert_eq!(from.toward(to, Progress::COMPLETE), to);
}

// Spec 0006, 3a.4 R2: a signed distance to a surface.

fn surface_distance(metres: f64) -> SurfaceDistance {
    SurfaceDistance::from_metres(metres).expect("test value is finite")
}

#[test]
fn a_surface_distance_keeps_its_sign() {
    assert_eq!(surface_distance(-0.25).metres(), -0.25);
    assert_eq!(surface_distance(1.5).metres(), 1.5);
    assert_eq!(surface_distance(0.0).metres(), 0.0);
}

#[test]
fn a_surface_distance_must_be_finite() {
    for metres in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            SurfaceDistance::from_metres(metres),
            Err(DistanceError::NotFinite),
            "{metres}"
        );
    }
}

#[test]
fn a_surface_distance_is_solid_at_zero_and_below() {
    assert!(surface_distance(-0.25).is_solid(), "inside solid");
    assert!(
        surface_distance(0.0).is_solid(),
        "on the surface (Decision 0005)"
    );
    assert!(!surface_distance(0.25).is_solid(), "in open air");
}

// Spec 0006, 3a.4 R2: operations on a surface distance that can't fail, so the terrain never
// handles a `Result` for a value it computed.

#[test]
fn outside_a_length_is_that_far_into_the_air() {
    assert_eq!(SurfaceDistance::outside(distance(0.25)).metres(), 0.25);
    assert!(!SurfaceDistance::outside(distance(0.25)).is_solid());
    assert!(
        SurfaceDistance::outside(WorldDistance::ZERO).is_solid(),
        "zero away is on the surface"
    );
}

#[test]
fn the_smaller_of_two_surface_distances_is_kept() {
    let inside = surface_distance(-0.25);
    let outside = surface_distance(0.5);
    assert_eq!(inside.min(outside), inside);
    assert_eq!(outside.min(inside), inside);
}

#[test]
fn toward_blends_two_surface_distances() {
    let (from, to) = (surface_distance(-0.5), surface_distance(0.5));
    let quarter = Progress::new(0.25).expect("test value is a progress");
    assert_eq!(from.toward(to, quarter).metres(), -0.25);
    assert_eq!(from.toward(to, Progress::NONE), from);
    assert_eq!(from.toward(to, Progress::COMPLETE), to);
}

#[test]
fn toward_stays_finite_between_the_largest_distances() {
    let (low, high) = (surface_distance(-f64::MAX), surface_distance(f64::MAX));
    let half = Progress::new(0.5).expect("test value is a progress");
    assert_eq!(low.toward(high, half).metres(), 0.0);
    assert_eq!(high.toward(high, half).metres(), f64::MAX);
}

#[test]
fn a_box_is_a_signed_distance_from_its_surface() {
    let cube = bounds((0.0, 0.0, 0.0), (2.0, 2.0, 2.0));
    let from = |x, y, z| cube.signed_distance_to(at(x, y, z)).metres();
    assert_eq!(from(1.0, 1.0, 0.5), -0.5, "inside: to the nearest face");
    assert_eq!(from(1.0, 1.0, 2.0), 0.0, "on a face");
    assert_eq!(from(1.0, 1.0, 3.0), 1.0, "outside a face");
    assert_eq!(from(5.0, 6.0, 1.0), 5.0, "outside an edge: 3 and 4 make 5");
    assert_eq!(from(-1.0, 1.0, 1.0), 1.0, "in negative space");
}

#[test]
fn a_box_distance_between_world_extremes_is_finite() {
    let corner = bounds((-LIMIT, -LIMIT, -LIMIT), (-LIMIT, -LIMIT, -LIMIT));
    let far = corner.signed_distance_to(at(LIMIT, LIMIT, LIMIT)).metres();
    assert!(far.is_finite() && far > 0.0, "{far}");
}

// Bounds enclosing two others, so a change's region can grow to cover the next.

#[test]
fn bounds_enclosing_both_take_the_lowest_and_highest_corners() {
    // Each box holds the lowest or highest value on some axes but not others, so a result
    // that copied either box's corner whole would be wrong on at least one axis.
    let a = bounds((-2.0, 1.0, 0.5), (3.0, 4.0, 6.0));
    let b = bounds((0.0, -1.5, 2.0), (5.0, 2.5, 6.25));
    let both = bounds((-2.0, -1.5, 0.5), (5.0, 4.0, 6.25));

    assert_eq!(a.enclosing(b), both);
    assert_eq!(b.enclosing(a), both, "order doesn't matter");
}

#[test]
fn bounds_have_volume_only_when_thicker_than_zero_on_every_axis() {
    assert!(bounds((0.0, 0.0, 0.0), (1.0, 1.0, 1.0)).has_volume());
    for flat in [
        bounds((0.0, 0.0, 0.0), (0.0, 1.0, 1.0)),
        bounds((0.0, 0.0, 0.0), (1.0, 0.0, 1.0)),
        bounds((0.0, 0.0, 0.0), (1.0, 1.0, 0.0)),
    ] {
        assert!(!flat.has_volume(), "{flat:?}");
    }
}

// Spec 0184, 4.1 point 10 (the review of #202): a body's lengths kept as distances, with no
// way to go out of range.

#[test]
fn a_distance_less_another_stops_at_zero() {
    assert_eq!(distance(1.75).less(distance(0.25)), distance(1.5));
    assert_eq!(distance(0.25).less(distance(1.75)), WorldDistance::ZERO);
}

#[test]
fn a_distance_scaled_by_a_share_stays_a_distance() {
    assert_eq!(distance(2.0).scaled_by(0.25), distance(0.5));
    assert_eq!(
        distance(2.0).scaled_by(-1.0),
        WorldDistance::ZERO,
        "no less than none"
    );
    assert_eq!(
        distance(2.0).scaled_by(f64::NAN),
        WorldDistance::ZERO,
        "nothing for no share"
    );
    assert_eq!(distance(2.0).scaled_by(f64::INFINITY), WorldDistance::MAX);
}
