//! Spec 0006, 3a.4 R4: a region's sampled volume and its tops (`specs/0006-the-split.md`).
//!
//! Written before the implementation. Each test builds a volume from a function of position,
//! sampled at every point of the region's sampled bounds (its 16³ samples and their two-sample
//! apron) in `read_block`'s order: z fastest, then y, then x. Tops found between samples are
//! compared within `TOLERANCE`.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use form::{Look, RegionIndex, SampledVolume, Top, VolumeError, VolumeSample};
use quantities::spatial::{SurfaceDistance, WorldCoordinate, WorldPosition};

const TOLERANCE: f64 = 1e-9;
/// Samples along each axis of a region's sampled bounds: 16 and two apron samples each side
/// (Decision 0117-1).
const SIDE: usize = 20;
const SPACING: f64 = 0.25;

fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).expect("test value is a coordinate")
}

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn region(x: i64, y: i64, z: i64) -> RegionIndex {
    RegionIndex { x, y, z }
}

/// Every sample point of `region`, z fastest, then y, then x.
fn sample_points(region: RegionIndex) -> Vec<(f64, f64, f64)> {
    let min = region
        .sampled_bounds()
        .expect("test regions are in the world")
        .min();
    let along = |start: WorldCoordinate, i: usize| {
        #[expect(clippy::cast_precision_loss, reason = "i is below 20")]
        let step = i as f64;
        start.metres() + step * SPACING
    };
    let mut points = Vec::with_capacity(SIDE * SIDE * SIDE);
    for i in 0..SIDE {
        for j in 0..SIDE {
            for k in 0..SIDE {
                points.push((along(min.x, i), along(min.y, j), along(min.z, k)));
            }
        }
    }
    points
}

fn sample(distance: f64, look: Look) -> VolumeSample {
    let distance = SurfaceDistance::from_metres(distance).expect("test distance is finite");
    VolumeSample {
        distance,
        look: distance.is_solid().then_some(look),
    }
}

/// The volume of `region` whose sample at each point is `sample_of` there.
fn volume(
    region: RegionIndex,
    sample_of: impl Fn((f64, f64, f64)) -> VolumeSample,
) -> SampledVolume {
    let samples = sample_points(region).into_iter().map(sample_of).collect();
    SampledVolume::new(region, samples).expect("test volumes have every sample")
}

/// Earthy ground below a flat top at `top` metres.
fn floor_at(region: RegionIndex, top: f64) -> SampledVolume {
    volume(region, |(_, _, z)| sample(z - top, Look::Earthy))
}

/// The tops in the column through `x`, `y`: their heights, lowest first.
fn heights_at(tops: &[Top], x: f64, y: f64) -> Vec<f64> {
    tops.iter()
        .filter(|top| {
            (top.at.x.metres() - x).abs() < TOLERANCE && (top.at.y.metres() - y).abs() < TOLERANCE
        })
        .map(|top| top.at.z.metres())
        .collect()
}

fn assert_near(actual: &[f64], expected: &[f64]) {
    assert_eq!(actual.len(), expected.len(), "{actual:?} vs {expected:?}");
    for (a, e) in actual.iter().zip(expected) {
        assert!((a - e).abs() < TOLERANCE, "{actual:?} vs {expected:?}");
    }
}

#[test]
fn a_volume_needs_exactly_its_samples() {
    let filler = sample(1.0, Look::Earthy);
    let count = SIDE * SIDE * SIDE;
    for wrong in [0, count - 1, count + 1] {
        assert_eq!(
            SampledVolume::new(region(0, 0, 0), vec![filler; wrong]).err(),
            Some(VolumeError::WrongCount),
            "{wrong} samples"
        );
    }
    let volume = SampledVolume::new(region(2, -1, 0), vec![filler; count]);
    assert_eq!(volume.map(|v| v.region()), Ok(region(2, -1, 0)));
}

#[test]
fn a_volume_gives_the_sample_at_a_point() {
    let volume = floor_at(region(0, 0, 0), 0.0);

    assert_eq!(
        volume.sample_at(at(1.0, 2.0, 0.5)),
        Some(sample(0.5, Look::Earthy))
    );
    assert_eq!(
        volume.sample_at(at(1.0, 2.0, -0.25)),
        Some(sample(-0.25, Look::Earthy)),
        "an apron sample"
    );
    assert_eq!(volume.sample_at(at(1.1, 2.0, 0.5)), None, "between samples");
    assert_eq!(volume.sample_at(at(4.5, 2.0, 0.5)), None, "past the apron");
}

#[test]
fn a_floor_between_samples_has_one_top_per_column() {
    let tops = floor_at(region(0, 0, 0), 0.1).tops();

    assert_eq!(tops.len(), 16 * 16, "one for each column the region owns");
    for top in &tops {
        assert!(
            (top.at.z.metres() - 0.1).abs() < TOLERANCE,
            "at its height, not snapped to a sample: {top:?}"
        );
    }
    let first_two: Vec<(f64, f64)> = tops
        .iter()
        .take(2)
        .map(|top| (top.at.x.metres(), top.at.y.metres()))
        .collect();
    assert_eq!(first_two, [(0.0, 0.0), (0.0, 0.25)], "x, then y");
}

#[test]
fn a_column_through_a_cave_has_two_tops() {
    // Ground up to 2.1 m, with a cave from 0.6 m to 1.4 m where 1 m <= x < 2 m.
    let volume = volume(region(0, 0, 0), |(x, _, z)| {
        let ground = z - 2.1;
        let cave = 0.4 - (z - 1.0).abs();
        let distance = if (1.0..2.0).contains(&x) {
            ground.max(cave)
        } else {
            ground
        };
        sample(distance, Look::Stony)
    });
    let tops = volume.tops();

    assert_near(&heights_at(&tops, 1.5, 1.5), &[0.6, 2.1]);
    assert_near(&heights_at(&tops, 0.5, 1.5), &[2.1]);
}

#[test]
fn a_top_carries_the_look_beneath_it() {
    // Earth up to 1 m with stone above it, up to 2.1 m, where x < 2 m; elsewhere earth only.
    let volume = volume(region(0, 0, 0), |(x, _, z)| {
        let look = if x < 2.0 && z >= 1.0 {
            Look::Stony
        } else {
            Look::Earthy
        };
        sample(z - 2.1, look)
    });
    let tops = volume.tops();
    let look_at = |x: f64| {
        tops.iter()
            .find(|top| (top.at.x.metres() - x).abs() < TOLERANCE)
            .map(|top| top.look)
    };

    assert_eq!(look_at(1.0), Some(Look::Stony));
    assert_eq!(look_at(3.0), Some(Look::Earthy));
}

#[test]
fn a_top_on_a_region_boundary_is_found_once() {
    // A floor whose top is exactly z = 0 m: the first sample of region z = -1's upper apron,
    // and the first sample region z = 0 owns.
    let below = floor_at(region(0, 0, -1), 0.0).tops();
    let above = floor_at(region(0, 0, 0), 0.0).tops();

    assert_eq!(below, [], "the region below doesn't draw it");
    assert_eq!(
        above.len(),
        16 * 16,
        "the region above draws it, once a column"
    );
    assert_near(&heights_at(&above, 2.0, 3.0), &[0.0]);
}

#[test]
fn a_region_without_a_surface_has_no_tops() {
    let air = volume(region(0, 0, 0), |_| sample(1.0, Look::Earthy));
    let solid = volume(region(0, 0, 0), |_| sample(-1.0, Look::Earthy));
    assert_eq!(air.tops(), []);
    assert_eq!(solid.tops(), []);
}

#[test]
fn each_sample_is_found_where_it_was_given() {
    // A volume whose distance encodes where each sample is, so mixing up x, y or z shows.
    let volume = volume(region(0, 0, 0), |(x, y, z)| {
        sample(x * 100.0 + y * 10.0 + z, Look::Stony)
    });
    for (x, y, z) in [
        (1.0, 2.0, 0.5),
        (2.0, 1.0, 0.5),
        (0.5, 0.5, 3.0),
        (3.75, -0.25, 1.25),
    ] {
        let found = volume.sample_at(at(x, y, z)).map(|s| s.distance.metres());
        let expected = x * 100.0 + y * 10.0 + z;
        assert!(
            found.is_some_and(|d| (d - expected).abs() < TOLERANCE),
            "at ({x}, {y}, {z}): {found:?}, not {expected}"
        );
    }
}

#[test]
fn a_solid_sample_with_no_look_has_no_top() {
    // How it stands until #110 (3b.1) separates a sample's features from its solidity: a
    // solid sample that carries no look is treated as nothing seen, so it gives no top.
    let unseen = volume(region(0, 0, 0), |(_, _, z)| VolumeSample {
        distance: SurfaceDistance::from_metres(z - 0.1).expect("finite"),
        look: None,
    });
    assert_eq!(unseen.tops(), []);
}

#[test]
fn a_volume_lists_its_samples_in_index_order() {
    // Spec 0006 3a.6: a mesher can scan them all at once, z fastest, then y, then x.
    let volume = volume(region(0, 0, 0), |(x, y, z)| {
        sample(x * 100.0 + y * 10.0 + z, Look::Stony)
    });
    let samples = volume.samples();
    assert_eq!(samples.len(), SIDE * SIDE * SIDE);
    for (i, j, k) in [(0, 0, 0), (2, 3, 4), (19, 0, 7), (5, 19, 19)] {
        assert_eq!(
            samples.get((i * SIDE + j) * SIDE + k).copied(),
            volume.get(i, j, k),
            "index ({i}, {j}, {k})"
        );
    }
}

#[test]
fn a_volume_gives_the_sample_at_an_index() {
    // Spec 0006 3a.6: a mesher walks the grid by index; index (0, 0, 0) is the sampled
    // bounds' minimum, z fastest, then y, then x, as at a point.
    let region = region(1, 0, -1);
    let volume = volume(region, |(x, y, z)| {
        sample(x * 100.0 + y * 10.0 + z, Look::Stony)
    });
    let min = region.sampled_bounds().expect("in the world").min();
    #[expect(clippy::cast_precision_loss, reason = "indices below 20")]
    let along = |start: WorldCoordinate, i: usize| start.metres() + i as f64 * SPACING;
    for (i, j, k) in [(0, 0, 0), (2, 3, 4), (19, 0, 7), (5, 19, 19)] {
        let point = at(along(min.x, i), along(min.y, j), along(min.z, k));
        assert_eq!(
            volume.get(i, j, k),
            volume.sample_at(point),
            "index ({i}, {j}, {k})"
        );
        assert!(volume.get(i, j, k).is_some(), "index ({i}, {j}, {k})");
    }
    assert_eq!(volume.get(20, 0, 0), None, "past the last x");
    assert_eq!(volume.get(0, 20, 0), None, "past the last y");
    assert_eq!(volume.get(0, 0, 20), None, "past the last z");
}
