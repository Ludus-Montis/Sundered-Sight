//! Spec 0130, 3b.2 R4: touch reports what the body meets, banded by acuity
//! (`specs/0130-the-stone-thats-soft.md`, Decision 0130-3).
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

use form::{Bands, Feature};
use game_sim::materials::{Appearance, Hardness, MaterialEntry, MaterialId, Materials, SrgbColour};
use game_sim::{
    intent::Intent,
    terrain::Terrain,
    world::{Acuity, EntityId, Physique, SenseAbility, World, WorldError},
};
use observation::{ContactPart, Noticed, Observation, PerceivedPosition, SenseKind};
use quantities::{
    motion::Speed,
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};
use senses::{Sense, Touch, observer_of};

fn table(materials: &[(&str, f64)]) -> Materials {
    let grey = Appearance {
        colour: SrgbColour {
            red: 0xc7,
            green: 0xc7,
            blue: 0xbd,
        },
    };
    let entry = |scale| MaterialEntry {
        hardness: Hardness::from_scale(scale).expect("test hardness is on the scale"),
        appearance: "grey_stone".to_owned(),
    };
    Materials::new(
        vec![("grey_stone".to_owned(), grey)],
        materials
            .iter()
            .map(|&(label, scale)| (label.to_owned(), entry(scale)))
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

fn physique(bands: u16) -> Physique {
    Physique {
        height: distance(1.8),
        step_height: distance(0.5),
        walking_speed: Speed::from_metres_per_second(1.5).expect("test value is a speed"),
        radius: distance(0.25),
        touch: SenseAbility {
            acuity: Acuity::new(NonZeroU16::new(bands).expect("test count is not zero")),
        },
    }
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
    world
        .spawn_creature(at(0.0, 0.0, 0.0), physique(bands))
        .expect("the origin has ground")
}

fn features(observation: &Observation) -> &[Feature] {
    match &observation.noticed {
        Noticed::Contact { features, .. } => features,
        other => panic!("expected a contact, got {other:?}"),
    }
}

/// What a touch of `bands` feels standing on a floor of hardness `scale`.
fn felt(scale: f64, bands: u16) -> Vec<Feature> {
    let materials = table(&[("floor", scale)]);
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
    vec![Feature::Hardness(
        Bands::new(from, to, of).expect("test bands are within their count"),
    )]
}

#[test]
fn touch_reports_the_band_it_felt() {
    // 4 bands, each 2.5 wide: [0, 2.5), [2.5, 5), [5, 7.5), [7.5, 10].
    assert_eq!(felt(1.0, 4), band(0, 1, 4));
    assert_eq!(felt(6.0, 4), band(2, 3, 4));
}

#[test]
fn near_an_edge_both_bands_are_felt() {
    // A quarter of a band is 0.625: 4.5 and 5.5 are both within it of the edge at 5.
    assert_eq!(felt(4.5, 4), band(1, 3, 4));
    assert_eq!(felt(5.5, 4), band(1, 3, 4));
    assert_eq!(
        felt(4.3, 4),
        band(1, 2, 4),
        "0.7 from the edge is clear of it"
    );
    // Exactly a quarter of a band from the edge at 5 is clear of it, either side: 4.375 and
    // 5.625 lie at 1.75 and 2.25 bands, exactly.
    assert_eq!(felt(4.375, 4), band(1, 2, 4), "a quarter below the edge");
    assert_eq!(felt(5.625, 4), band(2, 3, 4), "a quarter above the edge");
}

#[test]
fn a_fine_touch_tells_apart_what_a_coarse_one_confuses() {
    assert_eq!(felt(0.5, 4), felt(1.5, 4), "a coarse touch confuses them");
    assert_eq!(felt(0.5, 10), band(0, 1, 10));
    assert_eq!(felt(1.5, 10), band(1, 2, 10));
    assert_ne!(
        felt(6.02, 1000),
        felt(6.07, 1000),
        "a measuring touch tells hundredths apart"
    );
}

#[test]
fn the_top_band_ends_at_ten() {
    assert_eq!(felt(9.5, 4), band(3, 4, 4));
    assert_eq!(felt(10.0, 4), band(3, 4, 4));
    assert_eq!(felt(0.0, 4), band(0, 1, 4), "and the bottom starts at 0");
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
    let felt: Vec<&[Feature]> = observations.iter().map(features).collect();
    assert_eq!(
        felt,
        vec![band(0, 1, 4).as_slice(), band(2, 3, 4).as_slice()],
        "the floor underfoot first, then the wall"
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
    for feature in felt(6.0, 4) {
        assert!(
            matches!(feature, Feature::Hardness(_)),
            "touch can't make out {feature:?}"
        );
    }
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
