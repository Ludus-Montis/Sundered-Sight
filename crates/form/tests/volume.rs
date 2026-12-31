//! Spec 0006, 3a.4 R4 and 3a.6: a region's sampled volume (`specs/0006-the-split.md`); spec
//! 0130 (3b.1) R10: its samples are a distance and an entry of its palette
//! (`specs/0130-the-stone-thats-soft.md`, Decision 0110-1). `tops()` went with R10: the mesher
//! (Decision 0117-1) replaced it.
//!
//! Written before the implementation. Each test builds a volume from a function of position,
//! sampled at every point of the region's sampled bounds (its 16³ samples and their two-sample
//! apron) in `read_block`'s order: z fastest, then y, then x. Solid samples are seen as stone,
//! the palette's one entry beside nothing made out.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use form::{
    EntryIndex, Feature, Palette, PerceivedColour, RegionIndex, SampledVolume, VolumeError,
    VolumeSample,
};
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

/// A palette of one entry beside nothing made out, grey stone, and that entry's index.
fn stone_palette() -> (Palette, EntryIndex) {
    let mut palette = Palette::new();
    let grey = Feature::Colour(PerceivedColour::from_srgb([0xc7, 0xc7, 0xbd]));
    let stone = palette.entry_for(&[grey]).expect("room left");
    (palette, stone)
}

/// A sample `distance` from the surface: seen as stone where solid, nothing in open air.
fn sample(distance: f64) -> VolumeSample {
    let distance = SurfaceDistance::from_metres(distance).expect("test distance is finite");
    let (_, stone) = stone_palette();
    let entry = if distance.is_solid() {
        stone
    } else {
        EntryIndex::NOTHING
    };
    VolumeSample { distance, entry }
}

/// The volume of `region` whose sample at each point is `sample_of` there, with the stone
/// palette.
fn volume(
    region: RegionIndex,
    sample_of: impl Fn((f64, f64, f64)) -> VolumeSample,
) -> SampledVolume {
    let samples = sample_points(region).into_iter().map(sample_of).collect();
    let (palette, _) = stone_palette();
    SampledVolume::new(region, samples, palette).expect("test volumes have every sample")
}

/// Stone below a flat top at `top` metres.
fn floor_at(region: RegionIndex, top: f64) -> SampledVolume {
    volume(region, |(_, _, z)| sample(z - top))
}

#[test]
fn a_volume_needs_exactly_its_samples() {
    let filler = sample(1.0);
    let count = SIDE * SIDE * SIDE;
    for wrong in [0, count - 1, count + 1] {
        assert_eq!(
            SampledVolume::new(region(0, 0, 0), vec![filler; wrong], Palette::new()).err(),
            Some(VolumeError::WrongCount),
            "{wrong} samples"
        );
    }
    let volume = SampledVolume::new(region(2, -1, 0), vec![filler; count], Palette::new());
    assert_eq!(volume.map(|v| v.region()), Ok(region(2, -1, 0)));
}

#[test]
fn a_volume_gives_the_sample_at_a_point() {
    let volume = floor_at(region(0, 0, 0), 0.0);

    assert_eq!(volume.sample_at(at(1.0, 2.0, 0.5)), Some(sample(0.5)));
    assert_eq!(
        volume.sample_at(at(1.0, 2.0, -0.25)),
        Some(sample(-0.25)),
        "an apron sample"
    );
    assert_eq!(volume.sample_at(at(1.1, 2.0, 0.5)), None, "between samples");
    assert_eq!(volume.sample_at(at(4.5, 2.0, 0.5)), None, "past the apron");
}

#[test]
fn each_sample_is_found_where_it_was_given() {
    // A volume whose distance encodes where each sample is, so mixing up x, y or z shows.
    let volume = volume(region(0, 0, 0), |(x, y, z)| {
        sample(x * 100.0 + y * 10.0 + z)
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
fn a_volume_lists_its_samples_in_index_order() {
    // Spec 0006 3a.6: a mesher can scan them all at once, z fastest, then y, then x.
    let volume = volume(region(0, 0, 0), |(x, y, z)| {
        sample(x * 100.0 + y * 10.0 + z)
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
    let volume = volume(region, |(x, y, z)| sample(x * 100.0 + y * 10.0 + z));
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

#[test]
fn a_sample_must_name_a_palette_entry() {
    // An index from a palette with an entry, in a volume whose palette has only nothing.
    let (_, stone) = stone_palette();
    let solid = VolumeSample {
        distance: SurfaceDistance::from_metres(-1.0).expect("finite"),
        entry: stone,
    };
    let count = SIDE * SIDE * SIDE;

    assert_eq!(
        SampledVolume::new(region(0, 0, 0), vec![solid; count], Palette::new()).err(),
        Some(VolumeError::UnknownEntry)
    );
}

#[test]
fn a_volume_gives_what_each_sample_was_seen_as() {
    let volume = floor_at(region(0, 0, 0), 0.0);
    let seen_at = |z: f64| {
        let sample = volume.sample_at(at(1.0, 1.0, z)).expect("a sample point");
        volume
            .palette()
            .features(sample.entry)
            .map(<[Feature]>::to_vec)
    };
    let grey = Feature::Colour(PerceivedColour::from_srgb([0xc7, 0xc7, 0xbd]));

    assert_eq!(
        seen_at(-0.5),
        Some(vec![grey]),
        "solid stone below the floor"
    );
    assert_eq!(
        seen_at(0.5),
        Some(Vec::new()),
        "nothing made out in the air"
    );
}

#[test]
fn solidity_comes_from_the_distance_alone() {
    // A region sensed without features (echolocation, or in the dark) keeps its shape.
    let unseen = volume(region(0, 0, 0), |(_, _, z)| VolumeSample {
        distance: SurfaceDistance::from_metres(z - 0.1).expect("finite"),
        entry: EntryIndex::NOTHING,
    });
    let below = unseen
        .sample_at(at(1.0, 1.0, -0.5))
        .expect("a sample point");

    assert!(
        below.distance.is_solid(),
        "solid, though nothing was made out"
    );
    assert_eq!(below.entry, EntryIndex::NOTHING);
}
