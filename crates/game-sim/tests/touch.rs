//! Spec 0130, 3b.2 R1 and R3: a creature's touch acuity (a count of bands), and what its body
//! meets
//! (`specs/0130-the-stone-thats-soft.md`, Decision 0130-3).
//!
//! Written before the implementation. A soil floor with its top at 0 m spans x and y from
//! -10 m to 10 m, on a grid of 0.25 m. The creature starts at the origin: the repository's biped
//! from content, 1.8 m tall, its radius, step and walking speed its body's (spec 0184, 4.2),
//! walking unweighted, at once, as these rules were written before weight; with a touch of 4
//! bands. Each test puts its feature from x = 2 m, ahead of it along +x.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use anatomy::Body;
use std::{collections::BTreeMap, num::NonZeroU16};

use game_sim::materials::{
    Appearance, Fraction, Hardness, MaterialEntry, MaterialId, Materials, SrgbColour, Substance,
};
use game_sim::{
    intent::Intent,
    terrain::Terrain,
    world::{Acuity, Contact, EntityId, Physique, SenseAbility, Trial, World},
};
use quantities::{
    motion::Mass,
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};
use sense_kind::SenseKind;

const SPACING: f64 = 0.25;
const HEIGHT: f64 = 1.8;
const FEATURE_X: f64 = 2.0;
const TOLERANCE: f64 = 1e-9;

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
            ("earth".to_owned(), appearance(0x9e, 0x6b, 0x3d)),
            ("grey_stone".to_owned(), appearance(0xc7, 0xc7, 0xbd)),
        ],
        vec![
            ("soil".to_owned(), entry(0.5, "earth")),
            ("rock".to_owned(), entry(6.0, "grey_stone")),
        ],
    )
    .expect("the test materials are valid")
}

fn material(label: &str) -> MaterialId {
    materials()
        .material_named(label)
        .expect("the test materials have it")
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

fn touch(bands: u16) -> SenseAbility {
    SenseAbility {
        acuity: Acuity::new(NonZeroU16::new(bands).expect("test count is not zero")),
    }
}

fn body() -> Body {
    body_file::biped(
        distance(HEIGHT),
        Mass::from_kilograms(80.0).expect("test value is a mass"),
        &[],
    )
    .expect("the repository's biped builds")
}

fn senses() -> BTreeMap<SenseKind, SenseAbility> {
    [(SenseKind::Touch, touch(4)), (SenseKind::Sight, touch(4))]
        .into_iter()
        .collect()
}

/// What the biped moves by (spec 0184, 4.2: from its body).
fn physique() -> Physique {
    Physique::of(&body(), senses())
}

/// How far the creature walks in a tick: its walking speed for 1/30 s.
fn tick_travel() -> f64 {
    physique().walking_speed.metres_per_second() / 30.0
}

fn radius() -> f64 {
    physique().capsule.radius.metres()
}

fn step_height() -> f64 {
    physique().capsule.step_height.metres()
}

// THROWAWAY with the trial (spec 0184, 4.1 point 3): these rules were written for walking at
// once; the trial's unweighted walking keeps them so.
fn spawn(world: &mut World, at: WorldPosition) -> EntityId {
    let creature = world
        .spawn_creature(at, body(), senses())
        .expect("the test spawns in free space");
    world
        .set_trial(
            creature,
            Trial {
                weighted: false,
                ..Trial::default()
            },
        )
        .expect("the creature exists");
    creature
}

fn fill(terrain: &mut Terrain, min: (f64, f64, f64), max: (f64, f64, f64), label: &str) {
    let region = WorldBounds::new(at(min.0, min.1, min.2), at(max.0, max.1, max.2))
        .expect("test bounds are ordered");
    terrain
        .fill(region, material(label))
        .expect("test fills have volume");
}

/// The soil floor, and the soil below it down to -1 m, out to `end_x`.
fn floor_to(end_x: f64) -> Terrain {
    let mut terrain = Terrain::new(distance(SPACING)).expect("test spacing is valid");
    fill(
        &mut terrain,
        (-10.0, -10.0, -1.0),
        (end_x, 10.0, 0.0),
        "soil",
    );
    terrain
}

/// The floor, with a rock wall 2 m high from x = 2 m to 3 m.
fn floor_with_wall() -> Terrain {
    let mut terrain = floor_to(10.0);
    fill(
        &mut terrain,
        (FEATURE_X, -3.0, 0.0),
        (3.0, 3.0, 2.0),
        "rock",
    );
    terrain
}

fn world_with_creature(terrain: Terrain) -> (World, EntityId) {
    let mut world = World::new(terrain, materials());
    let creature = spawn(&mut world, at(0.0, 0.0, 0.0));
    (world, creature)
}

fn walk_east(world: &mut World, creature: EntityId, steps: u32) {
    let east = Direction::from_components(1.0, 0.0, 0.0).expect("test value is a direction");
    world
        .set_intent(creature, Intent::Move(east))
        .expect("the creature exists");
    for _ in 0..steps {
        world.step();
    }
}

fn stop(world: &mut World, creature: EntityId) {
    world
        .set_intent(creature, Intent::Stop)
        .expect("the creature exists");
    world.step();
}

fn pressed(world: &World, creature: EntityId) -> Option<Contact> {
    world
        .contacts_of(creature)
        .expect("the creature exists")
        .pressed
}

/// A world with one creature, and the id of a second creature spawned in another world:
/// an id this world never issued.
fn unknown_id_and_world() -> (EntityId, World) {
    let (mut other, _) = world_with_creature(floor_to(10.0));
    let unknown = spawn(&mut other, at(1.0, 0.0, 0.0));
    let (world, _) = world_with_creature(floor_to(10.0));
    (unknown, world)
}

// R1: a creature touches with its acuity.

#[test]
fn a_creature_touches_with_its_acuity() {
    let (world, creature) = world_with_creature(floor_to(10.0));
    assert_eq!(world.ability(creature, SenseKind::Touch), Some(touch(4)));
    assert_eq!(touch(4).acuity.bands().get(), 4);

    let (unknown, world) = unknown_id_and_world();
    assert_eq!(world.ability(unknown, SenseKind::Touch), None);
    assert_eq!(world.contacts_of(unknown), None);
}

// R3: the body's contacts are state.

#[test]
fn standing_feels_the_ground_underfoot() {
    let (world, creature) = world_with_creature(floor_to(10.0));

    let contacts = world.contacts_of(creature).expect("the creature exists");
    let underfoot = contacts.underfoot.expect("it stands on the floor");

    assert_eq!(underfoot.material, material("soil"));
    assert!(
        underfoot.at.x.metres().abs() < TOLERANCE && underfoot.at.y.metres().abs() < TOLERANCE,
        "felt below its feet, not at {:?}",
        underfoot.at
    );
    let z = underfoot.at.z.metres();
    assert!(
        (-SPACING - TOLERANCE..=TOLERANCE).contains(&z),
        "felt just below its feet, at {z} m"
    );
    assert_eq!(contacts.pressed, None, "standing presses nothing");
}

#[test]
fn walking_into_a_wall_presses_against_it() {
    let (mut world, creature) = world_with_creature(floor_with_wall());

    walk_east(&mut world, creature, 100);

    let contact = pressed(&world, creature).expect("the wall refuses the move");
    assert_eq!(contact.material, material("rock"));
    assert_eq!(
        world.terrain().sample(contact.at),
        Some(material("rock")),
        "the contact is a point of the wall"
    );
    let feet = world.position_of(creature).expect("the creature exists");
    let across =
        (contact.at.x.metres() - feet.x.metres()).hypot(contact.at.y.metres() - feet.y.metres());
    assert!(
        across <= radius() + tick_travel() + TOLERANCE,
        "the contact is at the body's surface: {across} m from its centre"
    );
    let up = contact.at.z.metres() - feet.z.metres();
    assert!(
        (step_height() - TOLERANCE..=HEIGHT + TOLERANCE).contains(&up),
        "the contact is between step height and head height: {up} m up"
    );
    let still = world.contacts_of(creature).expect("the creature exists");
    assert_eq!(
        still.underfoot.map(|contact| contact.material),
        Some(material("soil")),
        "the floor is still underfoot"
    );

    stop(&mut world, creature);
    assert_eq!(pressed(&world, creature), None, "stopping presses nothing");
}

#[test]
fn moving_freely_presses_nothing() {
    let (mut world, creature) = world_with_creature(floor_to(10.0));

    walk_east(&mut world, creature, 10);
    assert_eq!(pressed(&world, creature), None);

    stop(&mut world, creature);
    assert_eq!(pressed(&world, creature), None);
}

#[test]
fn a_drop_presses_nothing() {
    let mut terrain = floor_to(FEATURE_X);
    fill(
        &mut terrain,
        (FEATURE_X, -10.0, -3.0),
        (10.0, 10.0, -2.0),
        "soil",
    );
    let (mut world, creature) = world_with_creature(terrain);

    walk_east(&mut world, creature, 100);

    assert_eq!(
        pressed(&world, creature),
        None,
        "a move refused for lack of ground meets nothing"
    );
}

// Spec 0130, 3b.3a R12: a body sliding along a wall stays pressed against it
// (Decision 0130-4 point 5).

#[test]
fn a_sliding_body_stays_pressed() {
    let mut terrain = floor_to(10.0);
    fill(
        &mut terrain,
        (FEATURE_X, -9.0, 0.0),
        (3.0, 9.0, 2.0),
        "rock",
    );
    let (mut world, creature) = world_with_creature(terrain);
    let north_east = Direction::from_components(1.0, 1.0, 0.0).expect("test value is a direction");
    world
        .set_intent(creature, Intent::Move(north_east))
        .expect("the creature exists");

    // It reaches the wall within 50 ticks, then slides along it.
    for _ in 0..60 {
        world.step();
    }
    let mut felt_along = Vec::new();
    for _ in 0..20 {
        world.step();
        let contact = pressed(&world, creature).expect("sliding, it stays pressed to the wall");
        assert_eq!(contact.material, material("rock"));
        let x = contact.at.x.metres();
        assert!(
            (FEATURE_X - SPACING..FEATURE_X + SPACING).contains(&x),
            "pressed against the wall's face, at x = {x} m"
        );
        felt_along.push(contact.at.y.metres());
    }
    let first = felt_along.first().copied().unwrap_or_default();
    let last = felt_along.last().copied().unwrap_or_default();
    assert!(
        last - first > 10.0 * tick_travel() * 0.5,
        "the pressed point moves along the wall with the body: from y = {first} to {last} m"
    );
}
