//! Spec 0130, 3b.2 R1 and R3: a creature's touch acuity, and what its body meets
//! (`specs/0130-the-stone-thats-soft.md`, Decision 0130-3).
//!
//! Written before the implementation. A soil floor with its top at 0 m spans x and y from
//! -10 m to 10 m, on a grid of 0.25 m. The creature starts at the origin, 1.8 m tall, 0.25 m
//! round, stepping up to 0.5 m and walking 1.5 m/s: 0.05 m a tick. Each test puts its
//! feature from x = 2 m, ahead of it along +x.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use game_sim::materials::{Appearance, Hardness, MaterialEntry, MaterialId, Materials, SrgbColour};
use game_sim::{
    intent::Intent,
    terrain::Terrain,
    world::{Contact, EntityId, Physique, TouchAcuity, TouchAcuityError, World},
};
use quantities::{
    motion::Speed,
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};

const SPACING: f64 = 0.25;
const RADIUS: f64 = 0.25;
const STEP_HEIGHT: f64 = 0.5;
const HEIGHT: f64 = 1.8;
const TICK_TRAVEL: f64 = 0.05;
const FEATURE_X: f64 = 2.0;
const TOLERANCE: f64 = 1e-9;

fn materials() -> Materials {
    let appearance = |red, green, blue| Appearance {
        colour: SrgbColour { red, green, blue },
    };
    let entry = |scale, appearance: &str| MaterialEntry {
        hardness: Hardness::from_scale(scale).expect("test hardness is on the scale"),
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

fn acuity(width: f64) -> TouchAcuity {
    TouchAcuity::from_width(width).expect("test width is an acuity")
}

fn physique() -> Physique {
    Physique {
        height: distance(HEIGHT),
        step_height: distance(STEP_HEIGHT),
        walking_speed: Speed::from_metres_per_second(1.5).expect("test value is a speed"),
        radius: distance(RADIUS),
        touch: acuity(4.0),
    }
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
    let creature = world
        .spawn_creature(at(0.0, 0.0, 0.0), physique())
        .expect("the origin has ground");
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
    let unknown = other
        .spawn_creature(at(1.0, 0.0, 0.0), physique())
        .expect("the floor is within reach");
    let (world, _) = world_with_creature(floor_to(10.0));
    (unknown, world)
}

// R1: a touch acuity is a width on the hardness scale.

#[test]
fn an_acuity_is_a_width_on_the_scale() {
    for width in [0.1, 1.0, 4.0, 10.0] {
        let acuity = acuity(width);
        assert!(
            (acuity.width() - width).abs() < TOLERANCE,
            "width {width} came back as {}",
            acuity.width()
        );
    }
}

#[test]
fn an_acuity_off_the_scale_is_refused() {
    let refused = |width: f64| TouchAcuity::from_width(width).err();

    assert_eq!(refused(0.0), Some(TouchAcuityError::OutOfRange));
    assert_eq!(refused(-1.0), Some(TouchAcuityError::OutOfRange));
    assert_eq!(refused(10.5), Some(TouchAcuityError::OutOfRange));
    assert_eq!(refused(f64::NAN), Some(TouchAcuityError::NotFinite));
    assert_eq!(refused(f64::INFINITY), Some(TouchAcuityError::NotFinite));
    assert_ne!(
        TouchAcuityError::OutOfRange.to_string(),
        TouchAcuityError::NotFinite.to_string(),
        "each error says why"
    );
}

#[test]
fn a_creature_touches_with_its_acuity() {
    let (world, creature) = world_with_creature(floor_to(10.0));
    assert_eq!(world.touch_of(creature), Some(acuity(4.0)));

    let (unknown, world) = unknown_id_and_world();
    assert_eq!(world.touch_of(unknown), None);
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
        across <= RADIUS + TICK_TRAVEL + TOLERANCE,
        "the contact is at the body's surface: {across} m from its centre"
    );
    let up = contact.at.z.metres() - feet.z.metres();
    assert!(
        (STEP_HEIGHT - TOLERANCE..=HEIGHT + TOLERANCE).contains(&up),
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
