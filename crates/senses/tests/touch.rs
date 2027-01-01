//! Spec 0130, 3b.2 R4: touch reports what the body meets, banded by acuity
//! (`specs/0130-the-stone-thats-soft.md`, Decision 0130-3). 3b.3a R13: it feels texture too,
//! hardness first, then roughness, coarseness and slipperiness (Decision 0130-4).
//!
//! Written before the implementation. Each hardness case stands a creature on a floor of one
//! material, its top at 0 m on a 0.25 m grid, and reads the contact underfoot. An acuity of
//! n bands splits the scale from 0 to 10 evenly; within a quarter of a band of the edge
//! between two bands, both are felt as one.
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail the test on invalid fixtures, or on an observation of the wrong kind"
)]

use std::num::NonZeroU16;

use form::{Bands, Feature, Property};
use game_sim::materials::{
    Appearance, Fraction, Hardness, MaterialEntry, MaterialId, Materials, SrgbColour, Substance,
};
use game_sim::{
    intent::Intent,
    terrain::Terrain,
    world::{Acuity, EntityId, SenseAbility, SpawnError, Trial, World, WorldError},
};
use observation::{ContactPart, Noticed, Observation, PerceivedPosition, SenseKind};
use quantities::{
    motion::Mass,
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};
use senses::{Sense, Touch, observer_of};

fn substance(scale: f64, (roughness, coarseness, slipperiness): (f64, f64, f64)) -> Substance {
    let fraction = |value| Fraction::new(value).expect("test fraction lies from 0 to 1");
    Substance {
        hardness: Hardness::from_scale(scale).expect("test hardness is on the scale"),
        roughness: fraction(roughness),
        coarseness: fraction(coarseness),
        slipperiness: fraction(slipperiness),
    }
}

/// The texture every material of `table` has: smooth, fine, a little slick, clear of the
/// edges at 4 bands.
const TEXTURE: (f64, f64, f64) = (0.4, 0.1, 0.35);

fn table(materials: &[(&str, f64)]) -> Materials {
    let textured: Vec<(&str, f64, (f64, f64, f64))> = materials
        .iter()
        .map(|&(label, scale)| (label, scale, TEXTURE))
        .collect();
    table_of(&textured)
}

/// A table of materials, each with its hardness and its roughness, coarseness and
/// slipperiness.
fn table_of(materials: &[(&str, f64, (f64, f64, f64))]) -> Materials {
    let grey = Appearance {
        colour: SrgbColour {
            red: 0xc7,
            green: 0xc7,
            blue: 0xbd,
        },
        substance: substance(6.0, (0.6, 0.35, 0.15)),
    };
    let entry = |scale, texture| MaterialEntry {
        substance: substance(scale, texture),
        appearance: "grey_stone".to_owned(),
    };
    Materials::new(
        vec![("grey_stone".to_owned(), grey)],
        materials
            .iter()
            .map(|&(label, scale, substance)| (label.to_owned(), entry(scale, substance)))
            .collect(),
    )
    .expect("the test materials are valid")
}

fn id(materials: &Materials, label: &str) -> MaterialId {
    materials
        .material_named(label)
        .expect("the test materials have it")
}

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let coordinate =
        |metres| WorldCoordinate::from_metres(metres).expect("test value is a coordinate");
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a distance")
}

fn senses(bands: u16) -> std::collections::BTreeMap<observation::SenseKind, SenseAbility> {
    [observation::SenseKind::Touch, observation::SenseKind::Sight]
        .into_iter()
        .map(|sense| {
            (
                sense,
                SenseAbility {
                    acuity: Acuity::new(NonZeroU16::new(bands).expect("test count is not zero")),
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

fn fill(terrain: &mut Terrain, min: (f64, f64, f64), max: (f64, f64, f64), material: MaterialId) {
    let region = WorldBounds::new(at(min.0, min.1, min.2), at(max.0, max.1, max.2))
        .expect("test bounds are ordered");
    terrain
        .fill(region, material)
        .expect("test fills have volume");
}

fn floor_of(material: MaterialId) -> Terrain {
    let mut terrain = Terrain::new(distance(0.25)).expect("test spacing is valid");
    fill(
        &mut terrain,
        (-10.0, -10.0, -1.0),
        (10.0, 10.0, 0.0),
        material,
    );
    terrain
}

fn spawned(world: &mut World, bands: u16) -> EntityId {
    unweighted(world, at(0.0, 0.0, 0.0), senses(bands)).expect("the origin has ground")
}

fn features(observation: &Observation) -> &[Feature] {
    match &observation.noticed {
        Noticed::Contact { features, .. } => features,
        other => panic!("expected a contact, got {other:?}"),
    }
}

/// The hardness a touch of `bands` makes out standing on a floor of hardness `scale`.
fn hardness_underfoot(scale: f64, bands: u16) -> Vec<Feature> {
    let all = features_underfoot(&table(&[("floor", scale)]), bands);
    all.into_iter()
        .filter(|feature| matches!(feature, Feature::Banded(Property::Hardness, _)))
        .collect()
}

/// Everything a touch of `bands` feels standing on a floor of the table's material "floor".
fn features_underfoot(materials: &Materials, bands: u16) -> Vec<Feature> {
    let materials = materials.clone();
    let mut world = World::new(floor_of(id(&materials, "floor")), materials);
    let creature = spawned(&mut world, bands);

    let observations = Touch::new(creature)
        .observe(&world)
        .expect("the creature exists");
    let [underfoot] = observations.as_slice() else {
        panic!("expected only the floor underfoot, got {observations:?}");
    };
    features(underfoot).to_vec()
}

/// Bands `from` up to `to` of `of`, as touch reports them.
fn band(from: u16, to: u16, of: u16) -> Vec<Feature> {
    let of = NonZeroU16::new(of).expect("test count is not zero");
    vec![Feature::Banded(
        Property::Hardness,
        Bands::new(from, to, of).expect("test bands are within their count"),
    )]
}

#[test]
fn touch_reports_the_band_it_felt() {
    // 4 bands, each 2.5 wide: [0, 2.5), [2.5, 5), [5, 7.5), [7.5, 10].
    assert_eq!(hardness_underfoot(1.0, 4), band(0, 1, 4));
    assert_eq!(hardness_underfoot(6.0, 4), band(2, 3, 4));
}

#[test]
fn near_an_edge_both_bands_are_felt() {
    // A quarter of a band is 0.625: 4.5 and 5.5 are both within it of the edge at 5.
    assert_eq!(hardness_underfoot(4.5, 4), band(1, 3, 4));
    assert_eq!(hardness_underfoot(5.5, 4), band(1, 3, 4));
    assert_eq!(
        hardness_underfoot(4.3, 4),
        band(1, 2, 4),
        "0.7 from the edge is clear of it"
    );
    // Exactly a quarter of a band from the edge at 5 is clear of it, either side: 4.375 and
    // 5.625 lie at 1.75 and 2.25 bands, exactly.
    assert_eq!(
        hardness_underfoot(4.375, 4),
        band(1, 2, 4),
        "a quarter below the edge"
    );
    assert_eq!(
        hardness_underfoot(5.625, 4),
        band(2, 3, 4),
        "a quarter above the edge"
    );
}

#[test]
fn a_fine_touch_tells_apart_what_a_coarse_one_confuses() {
    assert_eq!(
        hardness_underfoot(0.5, 4),
        hardness_underfoot(1.5, 4),
        "a coarse touch confuses them"
    );
    assert_eq!(hardness_underfoot(0.5, 10), band(0, 1, 10));
    assert_eq!(hardness_underfoot(1.5, 10), band(1, 2, 10));
    assert_ne!(
        hardness_underfoot(6.02, 1000),
        hardness_underfoot(6.07, 1000),
        "a measuring touch tells hundredths apart"
    );
}

#[test]
fn the_top_band_ends_at_ten() {
    assert_eq!(hardness_underfoot(9.5, 4), band(3, 4, 4));
    assert_eq!(hardness_underfoot(10.0, 4), band(3, 4, 4));
    assert_eq!(
        hardness_underfoot(0.0, 4),
        band(0, 1, 4),
        "and the bottom starts at 0"
    );
}

/// A creature on a soft floor (1.0) that has walked east into a hard wall (6.0) at x = 2 m.
fn pressed_against_a_wall() -> (World, EntityId) {
    let materials = table(&[("soft", 1.0), ("hard", 6.0)]);
    let mut terrain = floor_of(id(&materials, "soft"));
    let hard = id(&materials, "hard");
    fill(&mut terrain, (2.0, -3.0, 0.0), (3.0, 3.0, 2.0), hard);
    let mut world = World::new(terrain, materials);
    let creature = spawned(&mut world, 4);
    let east = Direction::from_components(1.0, 0.0, 0.0).expect("test value is a direction");
    world
        .set_intent(creature, Intent::Move(east))
        .expect("the creature exists");
    for _ in 0..100 {
        world.step();
    }
    (world, creature)
}

#[test]
fn touch_reports_every_contact() {
    let (world, creature) = pressed_against_a_wall();

    let observations = Touch::new(creature)
        .observe(&world)
        .expect("the creature exists");

    let contacts = world.contacts_of(creature).expect("the creature exists");
    let places: Vec<WorldPosition> = [contacts.underfoot, contacts.pressed]
        .into_iter()
        .flatten()
        .map(|contact| contact.at)
        .collect();
    assert_eq!(places.len(), 2, "the floor underfoot and the wall pressed");
    let parts = [ContactPart::Underfoot, ContactPart::Body];
    assert_eq!(observations.len(), 2);
    for ((observation, place), expected_part) in observations.iter().zip(&places).zip(parts) {
        assert_eq!(observation.sense, SenseKind::Touch);
        assert_eq!(observation.observer, observer_of(creature));
        assert_eq!(observation.when, world.now());
        let Noticed::Contact { part, position, .. } = &observation.noticed else {
            panic!("expected a contact, got {:?}", observation.noticed);
        };
        assert_eq!(*part, expected_part, "the feet, then the body");
        assert_eq!(
            *position,
            PerceivedPosition::At {
                at: *place,
                precision: WorldDistance::ZERO,
            },
            "felt exactly where the body met it"
        );
    }
    let hardness: Vec<Option<&Feature>> = observations
        .iter()
        .map(|observation| features(observation).first())
        .collect();
    assert_eq!(
        hardness,
        vec![band(0, 1, 4).first(), band(2, 3, 4).first()],
        "the floor underfoot first, then the wall, each felt hardness first"
    );
}

#[test]
fn touch_of_an_unknown_observer_is_refused() {
    let materials = table(&[("floor", 1.0)]);
    let mut elsewhere = World::new(floor_of(id(&materials, "floor")), materials.clone());
    spawned(&mut elsewhere, 4);
    let unknown = spawned(&mut elsewhere, 4);
    let mut world = World::new(floor_of(id(&materials, "floor")), materials);
    spawned(&mut world, 4);

    assert_eq!(
        Touch::new(unknown).observe(&world),
        Err(WorldError::UnknownEntity)
    );
}

#[test]
fn touch_reports_no_colour() {
    for feature in features_underfoot(&table(&[("floor", 6.0)]), 4) {
        assert!(
            !matches!(feature, Feature::Colour(_)),
            "touch can't make out {feature:?}"
        );
    }
}

// R13: touch feels texture, each axis banded by the observer's acuity.

/// Bands `from` up to `to` of 4.
fn of_four(from: u16, to: u16) -> Bands {
    Bands::new(from, to, NonZeroU16::new(4).expect("4 is not zero"))
        .expect("test bands are within their count")
}

#[test]
fn touch_reports_texture() {
    // Chalk as the content gives it: hardness 1, roughness 0.4, coarseness 0.1, slipperiness
    // 0.35; at 4 bands each 0.25 wide.
    let chalk = table_of(&[("floor", 1.0, (0.4, 0.1, 0.35))]);
    assert_eq!(
        features_underfoot(&chalk, 4),
        vec![
            Feature::Banded(Property::Hardness, of_four(0, 1)),
            Feature::Banded(Property::Roughness, of_four(1, 2)),
            Feature::Banded(Property::Coarseness, of_four(0, 1)),
            Feature::Banded(Property::Slipperiness, of_four(1, 2)),
        ]
    );
    let rough = table_of(&[("floor", 6.0, (0.9, 0.65, 0.15))]);
    assert_eq!(
        features_underfoot(&rough, 4),
        vec![
            Feature::Banded(Property::Hardness, of_four(2, 3)),
            Feature::Banded(Property::Roughness, of_four(3, 4)),
            Feature::Banded(Property::Coarseness, of_four(2, 3)),
            Feature::Banded(Property::Slipperiness, of_four(0, 1)),
        ]
    );
}

#[test]
fn texture_near_an_edge_is_blurred() {
    // A quarter of a band is 0.0625: 0.45, 0.3 and 0.55 are within it of an edge.
    let near = table_of(&[("floor", 1.0, (0.45, 0.3, 0.55))]);
    assert_eq!(
        features_underfoot(&near, 4),
        vec![
            Feature::Banded(Property::Hardness, of_four(0, 1)),
            Feature::Banded(Property::Roughness, of_four(1, 3)),
            Feature::Banded(Property::Coarseness, of_four(0, 2)),
            Feature::Banded(Property::Slipperiness, of_four(1, 3)),
        ]
    );
}

#[test]
fn an_unknown_material_is_felt_as_nothing() {
    // The floor is made of the second material of a larger table than the world holds.
    let larger = table(&[("a", 1.0), ("b", 6.0)]);
    let smaller = table(&[("a", 1.0)]);
    let mut world = World::new(floor_of(id(&larger, "b")), smaller);
    let creature = spawned(&mut world, 4);

    let observations = Touch::new(creature)
        .observe(&world)
        .expect("the creature exists");

    let [underfoot] = observations.as_slice() else {
        panic!("expected one contact, got {observations:?}");
    };
    assert_eq!(features(underfoot), &[] as &[Feature]);
}
