//! Spec 0184 R24: the body sense (`specs/0184-a-body.md`, 4.2 point 7; Decision 0184-14).
//!
//! Written before the implementation. Each tick the body sense observes its creature's own body,
//! the shape of its parts and elements and its intended pose, exactly, and nobody else's. Every
//! creature feels its own body, whatever other senses it has. The bodies are the repository's
//! biped from content.
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail the test on invalid fixtures, or on an observation of the wrong kind"
)]

use std::{collections::BTreeMap, num::NonZeroU16};

use game_sim::{
    intent::Intent,
    materials::{
        Appearance, Fraction, Hardness, MaterialEntry, MaterialId, Materials, SrgbColour, Substance,
    },
    terrain::Terrain,
    world::{Acuity, EntityId, SenseAbility, World, WorldError},
};
use observation::{Noticed, Observation, PerceivedPosition, SenseKind};
use quantities::{
    motion::Mass,
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};
use senses::{BodySense, Sense, observer_of};

/// appearances under the game's own labels, as the stand-in looks find them (R7).
fn materials() -> Materials {
    let substance = |hardness, roughness, coarseness, slipperiness| Substance {
        hardness: Hardness::from_scale(hardness).expect("test hardness is on the scale"),
        roughness: Fraction::new(roughness).expect("test fraction lies from 0 to 1"),
        coarseness: Fraction::new(coarseness).expect("test fraction lies from 0 to 1"),
        slipperiness: Fraction::new(slipperiness).expect("test fraction lies from 0 to 1"),
    };
    let appearance = |red, green, blue| Appearance {
        colour: SrgbColour { red, green, blue },
        substance: substance(6.0, 0.6, 0.35, 0.15),
    };
    let entry = |scale, appearance: &str| MaterialEntry {
        substance: substance(scale, 0.6, 0.35, 0.15),
        appearance: appearance.to_owned(),
    };
    Materials::new(
        vec![
            (
                "sundered_sight:earth".to_owned(),
                appearance(0x9e, 0x6b, 0x3d),
            ),
            (
                "sundered_sight:grey_stone".to_owned(),
                appearance(0xc7, 0xc7, 0xbd),
            ),
        ],
        vec![
            ("soil".to_owned(), entry(0.5, "sundered_sight:earth")),
            ("rock".to_owned(), entry(6.0, "sundered_sight:grey_stone")),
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

fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).expect("test value is a coordinate")
}

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a distance")
}

fn floor_world() -> World {
    let mut terrain = Terrain::new(distance(0.5)).expect("test spacing is valid");
    let region = WorldBounds::new(at(-10.0, -10.0, -1.0), at(10.0, 10.0, 0.0))
        .expect("test bounds are ordered");
    terrain
        .fill(region, soil())
        .expect("test fills have volume");
    World::new(terrain, materials())
}

/// Touch alone: the body sense needs no ability of its own.
fn touch_only() -> BTreeMap<SenseKind, SenseAbility> {
    let ability = SenseAbility {
        acuity: Acuity::new(NonZeroU16::new(4).expect("4 is not zero")),
    };
    [(SenseKind::Touch, ability)].into_iter().collect()
}

fn spawn(world: &mut World, x: f64, y: f64) -> EntityId {
    let body = body_file::biped(
        distance(1.8),
        Mass::from_kilograms(80.0).expect("test value is a mass"),
        &[],
    )
    .expect("the repository's biped builds");
    world
        .spawn_creature(at(x, y, 0.0), body, touch_only())
        .expect("the floor is within reach")
}

fn feel(sense: &mut BodySense, world: &World) -> Vec<Observation> {
    sense.observe(world).expect("the observer exists")
}

/// The body sense's one observation, checked against the truth of `id`'s body.
fn assert_felt_exactly(world: &World, id: EntityId, felt: &[Observation]) {
    assert_eq!(felt.len(), 1, "one body is felt: its own");
    let observation = &felt[0];
    assert_eq!(observation.sense, SenseKind::Body);
    assert_eq!(observation.observer, observer_of(id));
    assert_eq!(observation.when, world.now());
    let Noticed::Body {
        shape,
        pose,
        position,
    } = &observation.noticed
    else {
        panic!("the body sense notices a body");
    };
    let body = world.body_of(id).expect("the creature has a body");
    assert_eq!(shape, body.shape(), "its shape, exactly");
    assert_eq!(Some(pose), world.pose_of(id), "its pose, exactly");
    let PerceivedPosition::At { at, precision } = *position else {
        panic!("the body sense places its body");
    };
    assert_eq!(at, world.position_of(id).expect("it exists"));
    assert_eq!(precision, distance(0.0));
}

// R24: the body sense feels its own body, exactly, and nobody else's.

#[test]
fn the_body_sense_feels_its_own_body() {
    let mut world = floor_world();
    let creature = spawn(&mut world, 1.0, 2.0);
    let mut sense = BodySense::new(creature);
    assert_felt_exactly(&world, creature, &feel(&mut sense, &world));

    let east = Direction::from_components(1.0, 0.0, 0.0).expect("a direction");
    world
        .set_intent(creature, Intent::Move(east))
        .expect("the creature exists");
    for _ in 0..10 {
        world.step();
        assert_felt_exactly(&world, creature, &feel(&mut sense, &world));
    }
}

#[test]
fn the_body_sense_feels_no_one_else() {
    let mut world = floor_world();
    let creature = spawn(&mut world, 0.0, 0.0);
    spawn(&mut world, 2.0, 0.0);
    spawn(&mut world, -2.0, 1.0);

    assert_felt_exactly(
        &world,
        creature,
        &feel(&mut BodySense::new(creature), &world),
    );
}

#[test]
fn an_unknown_creature_feels_nothing() {
    let world = floor_world();
    let mut other = floor_world();
    spawn(&mut other, 0.0, 0.0);
    let stranger = spawn(&mut other, 1.0, 0.0);

    assert_eq!(
        BodySense::new(stranger).observe(&world),
        Err(WorldError::UnknownEntity)
    );
}

#[test]
fn the_body_sense_is_one_of_the_senses() {
    let mut world = floor_world();
    let creature = spawn(&mut world, 0.0, 0.0);
    assert!(SenseKind::ALL.contains(&SenseKind::Body));
    assert_eq!(BodySense::new(creature).kind(), SenseKind::Body);
}
