//! Spec 0130, 3b.2 R4: touch reports what the body meets, banded by acuity
//! (`specs/0130-the-stone-thats-soft.md`, Decision 0130-3).
//!
//! Written before the implementation. Each hardness case stands a creature on a floor of one
//! material, its top at 0 m on a 0.25 m grid, and reads the contact underfoot. Bands are
//! anchored at 0; within a quarter of a width of the edge between two bands, both are felt as
//! one.
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail the test on invalid fixtures, or on an observation of the wrong kind"
)]

use form::{Feature, FeltHardness};
use game_sim::materials::{Appearance, Hardness, MaterialEntry, MaterialId, Materials, SrgbColour};
use game_sim::{
    intent::Intent,
    terrain::Terrain,
    world::{EntityId, Physique, TouchAcuity, World, WorldError},
};
use observation::{Noticed, Observation, PerceivedPosition, SenseKind};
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

fn physique(width: f64) -> Physique {
    Physique {
        height: distance(1.8),
        step_height: distance(0.5),
        walking_speed: Speed::from_metres_per_second(1.5).expect("test value is a speed"),
        radius: distance(0.25),
        touch: TouchAcuity::from_width(width).expect("test width is an acuity"),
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

fn spawned(world: &mut World, width: f64) -> EntityId {
    world
        .spawn_creature(at(0.0, 0.0, 0.0), physique(width))
        .expect("the origin has ground")
}

fn features(observation: &Observation) -> &[Feature] {
    match &observation.noticed {
        Noticed::Contact { features, .. } => features,
        other => panic!("expected a contact, got {other:?}"),
    }
}

/// What a touch of `width` feels standing on a floor of hardness `scale`.
fn felt(scale: f64, width: f64) -> Vec<Feature> {
    let materials = table(&[("floor", scale)]);
    let mut world = World::new(floor_of(id(&materials, "floor")), materials);
    let creature = spawned(&mut world, width);

    let observations = Touch::new(creature)
        .observe(&world)
        .expect("the creature exists");
    let [underfoot] = observations.as_slice() else {
        panic!("expected only the floor underfoot, got {observations:?}");
    };
    features(underfoot).to_vec()
}

fn band(from: f64, to: f64) -> Vec<Feature> {
    vec![Feature::Hardness(
        FeltHardness::between(from, to).expect("test band is on the scale"),
    )]
}

#[test]
fn touch_reports_the_band_it_felt() {
    assert_eq!(felt(1.0, 4.0), band(0.0, 4.0));
    assert_eq!(felt(6.0, 4.0), band(4.0, 8.0));
}

#[test]
fn near_an_edge_both_bands_are_felt() {
    // A quarter of 4 is 1: 3.5 and 4.5 are both within it of the edge at 4.
    assert_eq!(felt(3.5, 4.0), band(0.0, 8.0));
    assert_eq!(felt(4.5, 4.0), band(0.0, 8.0));
    assert_eq!(
        felt(2.9, 4.0),
        band(0.0, 4.0),
        "1.1 from the edge is clear of it"
    );
}

#[test]
fn a_fine_touch_tells_apart_what_a_coarse_one_confuses() {
    assert_eq!(
        felt(0.5, 4.0),
        felt(1.5, 4.0),
        "a coarse touch confuses them"
    );
    assert_eq!(felt(0.5, 1.0), band(0.0, 1.0));
    assert_eq!(felt(1.5, 1.0), band(1.0, 2.0));
}

#[test]
fn the_top_band_ends_at_ten() {
    assert_eq!(felt(9.5, 4.0), band(8.0, 10.0));
    assert_eq!(felt(10.0, 4.0), band(8.0, 10.0));
    assert_eq!(felt(0.0, 4.0), band(0.0, 4.0), "and the bottom starts at 0");
}

#[test]
fn touch_reports_every_contact() {
    let materials = table(&[("soft", 1.0), ("hard", 6.0)]);
    let mut terrain = floor_of(id(&materials, "soft"));
    fill(
        &mut terrain,
        (2.0, -3.0, 0.0),
        (3.0, 3.0, 2.0),
        id(&materials, "hard"),
    );
    let mut world = World::new(terrain, materials);
    let creature = spawned(&mut world, 4.0);
    let east = Direction::from_components(1.0, 0.0, 0.0).expect("test value is a direction");
    world
        .set_intent(creature, Intent::Move(east))
        .expect("the creature exists");
    for _ in 0..100 {
        world.step();
    }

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
    for (observation, place) in observations.iter().zip(&places) {
        assert_eq!(observation.sense, SenseKind::Touch);
        assert_eq!(observation.observer, observer_of(creature));
        assert_eq!(observation.when, world.now());
        let Noticed::Contact { position, .. } = &observation.noticed else {
            panic!("expected a contact, got {:?}", observation.noticed);
        };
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
        vec![band(0.0, 4.0).as_slice(), band(4.0, 8.0).as_slice()],
        "the floor underfoot first, then the wall"
    );
}

#[test]
fn touch_of_an_unknown_observer_is_refused() {
    let materials = table(&[("floor", 1.0)]);
    let mut elsewhere = World::new(floor_of(id(&materials, "floor")), materials.clone());
    spawned(&mut elsewhere, 4.0);
    let unknown = spawned(&mut elsewhere, 4.0);
    let mut world = World::new(floor_of(id(&materials, "floor")), materials);
    spawned(&mut world, 4.0);

    assert_eq!(
        Touch::new(unknown).observe(&world),
        Err(WorldError::UnknownEntity)
    );
}

#[test]
fn touch_reports_no_colour() {
    for feature in felt(6.0, 4.0) {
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
    let creature = spawned(&mut world, 4.0);

    let observations = Touch::new(creature)
        .observe(&world)
        .expect("the creature exists");

    let [underfoot] = observations.as_slice() else {
        panic!("expected one contact, got {observations:?}");
    };
    assert_eq!(features(underfoot), &[] as &[Feature]);
}
