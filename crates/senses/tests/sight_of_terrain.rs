//! Spec 0006, 3a.4 R5: sight sees the terrain (`specs/0006-the-split.md`); spec 0130 (3b.1)
//! R11: it reports what each sample looks like, its colour, through its region's palette
//! (`specs/0130-the-stone-thats-soft.md`, Decisions 0094-1, 0094-2, 0110-1). 3b.3a R14:
//! each entry is also the appearance's apparent hardness and texture, banded at the
//! observer's sight acuity, 4 here (Decision 0130-4).
//!
//! Written before the implementation. The world is a strip of room at 0.25 m: a soil floor
//! from x = 0 to 6 m and y = 0 to 3 m, its top at 0 m, 0.5 m thick, with a wall 2 m high
//! from x = 5 m, rock but for a stretch of chalk where y < 1 m. Rock and chalk share one
//! appearance, grey stone; soil looks like earth. Sight covers it grown by one sample on its
//! low side, so that faces on its low edge are seen: twelve regions, x -1 to 1, y -1 and 0,
//! z -1 and 0. Truth is read from the world, as sight reports it exactly until slice 4.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use game_sim::materials::{
    Appearance, Fraction, Hardness, MaterialEntry, MaterialId, Materials, SrgbColour, Substance,
};
use std::num::NonZeroU16;
use std::sync::Arc;

use form::{
    Bands, EntryIndex, Feature, PerceivedColour, PlaceForm, Property, RegionIndex, SampledVolume,
};
use game_sim::{
    terrain::{Terrain, TerrainSample},
    world::{Acuity, EntityId, SenseAbility, SpawnError, Trial, World},
};
use observation::{Noticed, Observation};
use quantities::{
    motion::Mass,
    spatial::{WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};
use senses::{Sense, Sight};

const EARTH: (u8, u8, u8) = (0x9e, 0x6b, 0x3d);
const GREY_STONE: (u8, u8, u8) = (0xc7, 0xc7, 0xbd);

/// The materials these tests fill with: soil, and rock and chalk that look alike, from one
/// table (spec 0130, 3b.1 R2). Sight reads no label, so these are any labels at all.
fn materials() -> Materials {
    let substance = |hardness, roughness, coarseness, slipperiness| Substance {
        hardness,
        roughness: Fraction::new(roughness).expect("test fraction lies from 0 to 1"),
        coarseness: Fraction::new(coarseness).expect("test fraction lies from 0 to 1"),
        slipperiness: Fraction::new(slipperiness).expect("test fraction lies from 0 to 1"),
    };
    let hardness = |scale| Hardness::from_scale(scale).expect("test hardness is on the scale");
    let appearance = |(red, green, blue), scale, (r, c, s)| Appearance {
        colour: SrgbColour { red, green, blue },
        substance: substance(hardness(scale), r, c, s),
    };
    let entry = |scale, (r, c, s), appearance: &str| MaterialEntry {
        substance: substance(hardness(scale), r, c, s),
        appearance: appearance.to_owned(),
    };
    // The repository's values (spec 0130, 3b.3a settled point 1).
    Materials::new(
        vec![
            (
                "earth".to_owned(),
                appearance(EARTH, 1.0, (0.6, 0.65, 0.15)),
            ),
            (
                "grey_stone".to_owned(),
                appearance(GREY_STONE, 6.0, (0.6, 0.35, 0.15)),
            ),
        ],
        vec![
            ("soil".to_owned(), entry(0.5, (0.6, 0.65, 0.15), "earth")),
            (
                "rock".to_owned(),
                entry(6.0, (0.6, 0.35, 0.15), "grey_stone"),
            ),
            (
                "chalk".to_owned(),
                entry(1.0, (0.4, 0.1, 0.35), "grey_stone"),
            ),
        ],
    )
    .expect("the test materials are valid")
}

/// Soil's id: the same in every table built from the same content.
fn soil() -> MaterialId {
    materials()
        .material_named("soil")
        .expect("the test materials have soil")
}

/// Rock's id.
fn rock() -> MaterialId {
    materials()
        .material_named("rock")
        .expect("the test materials have rock")
}

/// Chalk's id.
fn chalk() -> MaterialId {
    materials()
        .material_named("chalk")
        .expect("the test materials have chalk")
}

const SPACING: f64 = 0.25;
/// Samples along each axis of a region's sampled bounds: 16 and two apron samples each side
/// (Decision 0117-1).
const SIDE: usize = 20;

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

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a distance")
}

fn senses() -> std::collections::BTreeMap<observation::SenseKind, SenseAbility> {
    [observation::SenseKind::Touch, observation::SenseKind::Sight]
        .into_iter()
        .map(|sense| {
            (
                sense,
                SenseAbility {
                    acuity: Acuity::new(NonZeroU16::new(4).expect("4 is not zero")),
                },
            )
        })
        .collect()
}

/// Spawns the repository's biped from content at `at`, 1.8 m tall and 80 kg, sensing with
/// `senses`, walking unweighted, at once, as these rules were written before weight (spec 0184,
/// 4.2; THROWAWAY with the trial).
fn unweighted(
    world: &mut World,
    at: WorldPosition,
    senses: std::collections::BTreeMap<observation::SenseKind, SenseAbility>,
) -> Result<EntityId, SpawnError> {
    let body = body_file::biped(
        WorldDistance::from_metres(1.8).expect("test value is a distance"),
        Mass::from_kilograms(80.0).expect("test value is a mass"),
        &[],
    )
    .expect("the repository's biped builds");
    let id = world.spawn_creature(at, body, senses)?;
    world
        .set_trial(
            id,
            Trial {
                weighted: false,
                ..Trial::default()
            },
        )
        .expect("the creature exists");
    Ok(id)
}

/// The strip of room, stored at `spacing`, with one creature standing on its floor.
fn room_at(spacing: f64) -> (World, EntityId) {
    let mut terrain = Terrain::new(distance(spacing)).expect("test spacing is valid");
    terrain
        .fill(bounds((0.0, 0.0, -0.5), (6.0, 3.0, 0.0)), soil())
        .expect("test fills have volume");
    terrain
        .fill(bounds((5.0, 0.0, 0.0), (6.0, 3.0, 2.0)), rock())
        .expect("test fills have volume");
    terrain
        .fill(bounds((5.0, 0.0, 0.0), (6.0, 1.0, 2.0)), chalk())
        .expect("test fills have volume");
    let mut world = World::new(terrain, materials());
    let creature =
        unweighted(&mut world, at(1.0, 1.0, 0.0), senses()).expect("the floor is within reach");
    (world, creature)
}

fn room() -> (World, EntityId) {
    room_at(SPACING)
}

fn look(sight: &mut Sight, world: &World) -> Vec<Observation> {
    sight.observe(world).expect("the observer exists")
}

/// The regions sight reported, in the order reported.
fn places(observations: &[Observation]) -> Vec<Arc<SampledVolume>> {
    observations
        .iter()
        .filter_map(|o| match &o.noticed {
            Noticed::Place(PlaceForm::Region(volume)) => Some(Arc::clone(volume)),
            Noticed::Presence { .. } | Noticed::Contact { .. } | Noticed::Body { .. } => None,
        })
        .collect()
}

fn regions(observations: &[Observation]) -> Vec<RegionIndex> {
    places(observations).iter().map(|v| v.region()).collect()
}

/// The regions sight should see: those covering the terrain's extent grown by one sample on
/// its low side.
fn regions_to_see(world: &World) -> Vec<RegionIndex> {
    let extent = world.terrain().extent().expect("the room has terrain");
    let (min, max) = (extent.min(), extent.max());
    let grown = WorldBounds::new(
        at(
            min.x.metres() - SPACING,
            min.y.metres() - SPACING,
            min.z.metres() - SPACING,
        ),
        max,
    )
    .expect("growing the low side keeps the bounds ordered");
    RegionIndex::covering(grown)
}

/// The volume sight saw of the region containing `point`.
fn seen_region(seen: &[Arc<SampledVolume>], point: WorldPosition) -> Arc<SampledVolume> {
    let region = RegionIndex::containing(point);
    let volume = seen
        .iter()
        .find(|v| v.region() == region)
        .expect("the region is seen");
    Arc::clone(volume)
}

/// Every sample point of `region`, in `read_block`'s order: z fastest, then y, then x.
fn sample_points(region: RegionIndex) -> Vec<WorldPosition> {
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
                points.push(at(along(min.x, i), along(min.y, j), along(min.z, k)));
            }
        }
    }
    points
}

/// The truth at every sample point of `region`, in the same order.
fn truth(world: &World, region: RegionIndex) -> Vec<TerrainSample> {
    let mut samples = Vec::new();
    let bounds = region
        .sampled_bounds()
        .expect("test regions are in the world");
    world
        .terrain()
        .read_block(bounds, &mut samples)
        .expect("regions lie on the terrain's sample points");
    samples
}

/// Bands `from` up to `to` of 4, sight's acuity here.
fn of_four(from: u16, to: u16) -> Bands {
    Bands::new(from, to, NonZeroU16::new(4).expect("4 is not zero"))
        .expect("test bands are within their count")
}

/// What sight should make out of `material`: its appearance's colour, then its apparent
/// hardness, roughness, coarseness and slipperiness at 4 bands; nothing in the air.
fn expected(world: &World, material: Option<MaterialId>) -> Vec<Feature> {
    let materials = world.materials();
    let Some(colour) = material
        .and_then(|material| materials.material(material))
        .and_then(|material| materials.appearance(material.appearance))
        .map(|appearance| appearance.colour)
    else {
        return Vec::new();
    };
    let seen = |hardness, coarseness| {
        vec![
            Feature::Colour(PerceivedColour::from_srgb([
                colour.red,
                colour.green,
                colour.blue,
            ])),
            Feature::Banded(Property::Hardness, hardness),
            Feature::Banded(Property::Roughness, of_four(2, 3)),
            Feature::Banded(Property::Coarseness, coarseness),
            Feature::Banded(Property::Slipperiness, of_four(0, 1)),
        ]
    };
    if (colour.red, colour.green, colour.blue) == EARTH {
        // Looks soft (0.1) and coarse (0.65).
        seen(of_four(0, 1), of_four(2, 3))
    } else {
        // Looks hard (0.6) and fine (0.35).
        seen(of_four(2, 3), of_four(1, 2))
    }
}

/// What `volume` says was made out at `point`: its palette entry's features.
fn seen_at(volume: &SampledVolume, point: WorldPosition) -> Vec<Feature> {
    let sample = volume
        .sample_at(point)
        .expect("a sample point of its region");
    volume
        .palette()
        .features(sample.entry)
        .expect("a sample names an entry of its palette")
        .to_vec()
}

/// The palette entry `volume` gives the sample at `point`.
fn entry_at(volume: &SampledVolume, point: WorldPosition) -> EntryIndex {
    volume.sample_at(point).expect("a sample point").entry
}

#[test]
fn the_first_look_sees_every_region_of_the_terrain() {
    let (world, creature) = room();
    let seen = look(&mut Sight::new(creature), &world);

    assert_eq!(
        regions(&seen),
        regions_to_see(&world),
        "each once, in order"
    );
    assert_eq!(regions(&seen).len(), 12);
    assert!(
        seen.iter()
            .all(|o| !matches!(o.noticed, Noticed::Presence { .. })),
        "alone, it sees no presence: its own body is its body sense's (spec 0184, 4.2 R24)"
    );
}

#[test]
fn a_region_is_seen_as_the_terrain_there() {
    let (world, creature) = room();
    let seen = look(&mut Sight::new(creature), &world);

    for volume in places(&seen) {
        let points = sample_points(volume.region());
        for (point, truth) in points.into_iter().zip(truth(&world, volume.region())) {
            let sample = volume
                .sample_at(point)
                .expect("a sample point of its region");
            assert_eq!(sample.distance, truth.distance, "distance at {point:?}");
            assert_eq!(
                seen_at(&volume, point),
                expected(&world, truth.material),
                "seen at {point:?}"
            );
        }
    }
}

#[test]
fn air_is_nothing_made_out() {
    let (world, creature) = room();
    let seen = places(&look(&mut Sight::new(creature), &world));
    let air = at(1.0, 1.0, 1.0);

    assert_eq!(entry_at(&seen_region(&seen, air), air), EntryIndex::NOTHING);
}

#[test]
fn rock_and_chalk_are_seen_alike() {
    // Both in region (1, 0, 0): one palette entry, the same colour (Decision 0021-3).
    let (world, creature) = room();
    let seen = places(&look(&mut Sight::new(creature), &world));
    let (rock_at, chalk_at) = (at(5.5, 2.0, 1.0), at(5.5, 0.5, 1.0));
    let wall = seen_region(&seen, rock_at);

    assert_eq!(
        wall.region(),
        RegionIndex::containing(chalk_at),
        "one region"
    );
    assert_eq!(
        entry_at(&wall, rock_at),
        entry_at(&wall, chalk_at),
        "one entry"
    );
    assert_eq!(
        seen_at(&wall, chalk_at),
        expected(&world, Some(rock())),
        "grey stone's colour and apparent values"
    );
}

#[test]
fn sight_reports_the_apparent_values() {
    let (world, creature) = room();
    let seen = places(&look(&mut Sight::new(creature), &world));
    let floor = at(1.0, 1.0, -0.25);

    assert_eq!(
        seen_at(&seen_region(&seen, floor), floor),
        vec![
            Feature::Colour(PerceivedColour::from_srgb([0x9e, 0x6b, 0x3d])),
            Feature::Banded(Property::Hardness, of_four(0, 1)),
            Feature::Banded(Property::Roughness, of_four(2, 3)),
            Feature::Banded(Property::Coarseness, of_four(2, 3)),
            Feature::Banded(Property::Slipperiness, of_four(0, 1)),
        ],
        "earth's colour, and how it looks, banded at sight's acuity"
    );
}

#[test]
fn chalk_looks_hard() {
    // Chalk is soft (1.0), smooth, fine and a little slick; it looks as grey stone does.
    let (world, creature) = room();
    let seen = places(&look(&mut Sight::new(creature), &world));
    let chalk_at = at(5.5, 0.5, 1.0);
    let seen_there = seen_at(&seen_region(&seen, chalk_at), chalk_at);

    assert!(
        seen_there.contains(&Feature::Banded(Property::Hardness, of_four(2, 3))),
        "looks hard: {seen_there:?}"
    );
    for truth in [
        Feature::Banded(Property::Hardness, of_four(0, 1)),
        Feature::Banded(Property::Roughness, of_four(1, 2)),
        Feature::Banded(Property::Coarseness, of_four(0, 1)),
        Feature::Banded(Property::Slipperiness, of_four(1, 2)),
    ] {
        assert!(
            !seen_there.contains(&truth),
            "sight never reports chalk's true {truth:?}"
        );
    }
}

#[test]
fn soil_is_seen_otherwise() {
    let (world, creature) = room();
    let seen = places(&look(&mut Sight::new(creature), &world));
    let (floor, wall) = (at(1.0, 1.0, -0.25), at(5.5, 2.0, 1.0));

    let soil_seen = seen_at(&seen_region(&seen, floor), floor);
    assert_eq!(soil_seen, expected(&world, Some(soil())), "earth's colour");
    assert_ne!(soil_seen, seen_at(&seen_region(&seen, wall), wall));
}

#[test]
fn sight_reports_only_what_appears() {
    // Decision 0094-1, as 0130-4 changes it: sight reports how a thing looks, colour and the
    // apparent hardness and texture, never solidity or what a thing is.
    let (world, creature) = room();
    for volume in places(&look(&mut Sight::new(creature), &world)) {
        for point in sample_points(volume.region()) {
            for feature in seen_at(&volume, point) {
                assert!(
                    matches!(feature, Feature::Colour(_) | Feature::Banded(..)),
                    "only what appears at {point:?}: {feature:?}"
                );
            }
        }
    }
}

#[test]
fn a_face_on_the_terrains_low_edge_is_seen() {
    // The floor's outer face at x = 0 lies between the air sample at x = -0.25 m and the
    // solid one at 0 m: in a cell that starts in region x = -1, below the extent.
    let (world, creature) = room();
    let seen = places(&look(&mut Sight::new(creature), &world));
    let below = seen_region(&seen, at(-0.25, 1.0, -0.25));

    assert_eq!(below.region(), RegionIndex { x: -1, y: 0, z: -1 });
    let solid = |x| {
        below
            .sample_at(at(x, 1.0, -0.25))
            .map(|s| s.distance.is_solid())
    };
    assert_eq!(solid(-0.25), Some(false), "its own last sample is air");
    assert_eq!(solid(0.0), Some(true), "its apron holds the floor");
}

#[test]
fn unchanged_terrain_is_not_seen_again() {
    let (mut world, creature) = room();
    let mut sight = Sight::new(creature);
    look(&mut sight, &world);

    assert_eq!(places(&look(&mut sight, &world)), [], "at once");
    world.step();
    assert_eq!(places(&look(&mut sight, &world)), [], "a tick later");
}

#[test]
fn terrain_is_seen_again_after_it_changes() {
    let (mut world, creature) = room();
    let mut sight = Sight::new(creature);
    look(&mut sight, &world);

    world
        .fill(bounds((2.0, 2.0, 0.0), (3.0, 3.0, 1.0)), rock())
        .expect("test fills have volume");
    let seen = look(&mut sight, &world);

    assert_eq!(
        regions(&seen),
        regions_to_see(&world),
        "every region, until #106"
    );
    let changed = places(&seen)
        .into_iter()
        .find(|v| v.region() == RegionIndex::containing(at(2.5, 2.5, 0.5)))
        .expect("the changed region is seen");
    assert_eq!(
        seen_at(&changed, at(2.5, 2.5, 0.5)),
        expected(&world, Some(rock())),
        "as it is now"
    );
    assert_eq!(places(&look(&mut sight, &world)), [], "and then not again");
}

#[test]
fn a_new_sight_takes_a_full_first_look() {
    let (world, creature) = room();
    look(&mut Sight::new(creature), &world);
    assert_eq!(regions(&look(&mut Sight::new(creature), &world)).len(), 12);
}

#[test]
fn terrain_at_another_spacing_is_not_seen() {
    // Until acuity resamples (slice 4), sight reads only terrain stored at its own spacing.
    let (world, creature) = room_at(0.5);
    let seen = look(&mut Sight::new(creature), &world);
    assert_eq!(places(&seen), []);
    assert_eq!(
        seen.len(),
        0,
        "nothing at all is seen: not even itself (spec 0184, 4.2 R24)"
    );
}
