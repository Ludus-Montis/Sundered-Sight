//! Spec 0004 R1 and R5: a character standing in the room
//! (`specs/0004-a-character-in-the-room.md`, step 1).
//!
//! Written before the implementation. Every terrain here has a soil floor with its top at
//! 0 m, spanning x and y from -10 m to 10 m, with a grid spacing of 0.5 m. The character is
//! 1.8 m tall and steps up to 0.5 m. Positions are compared within `TOLERANCE`. Walking
//! (R6–R8) comes with step 2.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use game_sim::motion::Speed;
use game_sim::spatial::{WorldBounds, WorldCoordinate, WorldDistance, WorldPosition};
use game_sim::terrain::{Material, Terrain};
use game_sim::time::{SimDuration, SimTime};
use game_sim::world::{EntityId, Physique, SpawnError, World};

const TOLERANCE: f64 = 1e-9;
const SPACING: f64 = 0.5;

fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).expect("test value is a coordinate")
}

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a distance")
}

fn physique() -> Physique {
    Physique {
        height: distance(1.8),
        step_height: distance(0.5),
        walking_speed: Speed::from_metres_per_second(1.5).expect("test value is a speed"),
    }
}

/// Fills the box from `min` to `max` with `material`.
fn fill(terrain: &mut Terrain, min: (f64, f64, f64), max: (f64, f64, f64), material: Material) {
    let region = WorldBounds::new(at(min.0, min.1, min.2), at(max.0, max.1, max.2))
        .expect("test bounds are ordered");
    terrain.fill(region, material);
}

fn empty_terrain() -> Terrain {
    Terrain::new(distance(SPACING)).expect("test spacing is valid")
}

/// The soil floor every test stands on, with its top at 0 m.
fn floor() -> Terrain {
    let mut terrain = empty_terrain();
    fill(
        &mut terrain,
        (-10.0, -10.0, -1.0),
        (10.0, 10.0, 0.0),
        Material::Soil,
    );
    terrain
}

/// A world on `terrain`, with one character spawned at the origin.
fn world_with_character(terrain: Terrain) -> (World, EntityId) {
    let mut world = World::new(terrain);
    let character = world
        .spawn_character(at(0.0, 0.0, 0.0), physique())
        .expect("the origin has ground");
    (world, character)
}

fn run(world: &mut World, steps: u32) {
    for _ in 0..steps {
        world.step();
    }
}

fn position(world: &World, character: EntityId) -> (f64, f64, f64) {
    let feet = world.position_of(character).expect("the character exists");
    (feet.x.metres(), feet.y.metres(), feet.z.metres())
}

fn assert_near(actual: (f64, f64, f64), expected: (f64, f64, f64)) {
    let close = (actual.0 - expected.0).abs() <= TOLERANCE
        && (actual.1 - expected.1).abs() <= TOLERANCE
        && (actual.2 - expected.2).abs() <= TOLERANCE;
    assert!(close, "expected about {expected:?}, got {actual:?}");
}

// R1 (the world's clock): time advances in whole ticks, one per step.

#[test]
fn a_new_world_starts_at_the_start_of_time() {
    assert_eq!(World::new(floor()).now(), SimTime::START);
}

#[test]
fn each_step_advances_the_world_by_one_tick() {
    let mut world = World::new(floor());

    run(&mut world, 3);

    assert_eq!(world.now(), SimTime::START + SimDuration::from_ticks(3));
}

// R5: A character spawns standing on the ground.

#[test]
fn a_character_spawned_just_above_the_floor_stands_on_it() {
    let mut world = World::new(floor());

    let character = world
        .spawn_character(at(1.0, -2.0, 0.3), physique())
        .expect("the floor is within reach");

    assert_near(position(&world, character), (1.0, -2.0, 0.0));
}

#[test]
fn a_character_cannot_spawn_without_ground_within_reach() {
    let mut world = World::new(floor());

    let too_high = world.spawn_character(at(0.0, 0.0, 2.0), physique());
    let over_nothing = world.spawn_character(at(50.0, 50.0, 0.0), physique());

    assert_eq!(too_high, Err(SpawnError::NoGround));
    assert_eq!(over_nothing, Err(SpawnError::NoGround));
}

#[test]
fn each_character_gets_its_own_id() {
    let mut world = World::new(floor());

    let first = world.spawn_character(at(0.0, 0.0, 0.0), physique());
    let second = world.spawn_character(at(1.0, 0.0, 0.0), physique());

    assert_ne!(first, second);
}

/// An id from a world with two characters is unknown to a world built the same way with
/// one: ids are deterministic, so the one world's only id is the other's first.
fn unknown_id_and_world() -> (EntityId, World) {
    let (mut other, _) = world_with_character(floor());
    let unknown = other
        .spawn_character(at(1.0, 0.0, 0.0), physique())
        .expect("the floor is within reach");
    let (world, _) = world_with_character(floor());
    (unknown, world)
}

#[test]
fn an_unknown_id_has_no_position() {
    let (unknown, world) = unknown_id_and_world();

    assert_eq!(world.position_of(unknown), None);
}
