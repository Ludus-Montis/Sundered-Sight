#![expect(
    clippy::float_cmp,
    reason = "every surface here lies on a grid point, so elevations are exact"
)]

use super::{Capsule, EntityId, Physique, SpawnError, Terrain, World};
use crate::{
    materials::test_table::soil,
    motion::{Force, Mass, Speed, TurnRate},
    spatial::{WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};

fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).expect("test value is a valid coordinate")
}

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a valid distance")
}

fn stepping(step_height: f64) -> Physique {
    Physique {
        capsule: Capsule {
            height: distance(1.8),
            radius: distance(0.25),
            step_height: distance(step_height),
            mass: Mass::from_kilograms(80.0).expect("test value is a mass"),
        },
        walking_speed: Speed::from_metres_per_second(1.5).expect("test value is a valid speed"),
        strength: Force::from_newtons(500.0).expect("test value is a force"),
        turn_rate: TurnRate::from_turns_per_second(1.0).expect("test value is a turn rate"),
        senses: std::collections::BTreeMap::new(),
    }
}

/// Fills a layer 20 m by 20 m around the origin, from `bottom` up to `top`.
fn layer(terrain: &mut Terrain, bottom: f64, top: f64) {
    let region = WorldBounds::new(at(-10.0, -10.0, bottom), at(10.0, 10.0, top))
        .expect("test bounds are ordered");
    terrain
        .fill(region, soil())
        .expect("test fills have volume");
}

/// A world whose floor's top is at 0 m, with a grid spacing of 0.25 m.
fn floored_world() -> World {
    let mut terrain = Terrain::new(distance(0.25)).expect("test spacing is valid");
    layer(&mut terrain, -1.0, 0.0);
    World::new(terrain, crate::materials::test_table::table())
}

/// A floored world with a shelf over the floor, from 1 m up to its top at 1.5 m: too low to
/// stand under for a body 1.8 m tall.
fn shelved_world() -> World {
    let mut world = floored_world();
    layer(&mut world.terrain, 1.0, 1.5);
    world
}

/// A floored world with a shelf from 2.5 m up to its top at 3 m: high enough to stand under.
fn high_shelved_world() -> World {
    let mut world = floored_world();
    layer(&mut world.terrain, 2.5, 3.0);
    world
}

fn elevation_of(world: &World, id: EntityId) -> f64 {
    world
        .position_of(id)
        .expect("the creature exists")
        .z
        .metres()
}

#[test]
fn ids_are_handed_out_in_order_from_zero() {
    let mut world = floored_world();

    let first = world.spawn_creature(at(0.0, 0.0, 0.0), stepping(0.5));
    let second = world.spawn_creature(at(1.0, 0.0, 0.0), stepping(0.5));

    assert_eq!(first, Ok(EntityId(0)));
    assert_eq!(second, Ok(EntityId(1)));
}

#[test]
fn a_spawn_with_no_room_uses_up_no_id() {
    let mut world = floored_world();

    let failed = world.spawn_creature(at(0.0, 0.0, -0.5), stepping(0.5));
    let next = world.spawn_creature(at(0.0, 0.0, 0.0), stepping(0.5));

    assert_eq!(failed, Err(SpawnError::NoRoom));
    assert_eq!(next, Ok(EntityId(0)));
}

#[test]
fn a_world_out_of_ids_spawns_nothing() {
    let mut world = floored_world();
    world.next_id = u64::MAX;

    let spawned = world.spawn_creature(at(0.0, 0.0, 0.0), stepping(0.5));

    assert_eq!(spawned, Err(SpawnError::NoIdsLeft));
    assert!(world.creatures.is_empty());
    assert_eq!(world.next_id, u64::MAX);
}

#[test]
fn no_room_is_reported_before_running_out_of_ids() {
    let mut world = floored_world();
    world.next_id = u64::MAX;

    let spawned = world.spawn_creature(at(0.0, 0.0, -0.5), stepping(0.5));

    assert_eq!(spawned, Err(SpawnError::NoRoom));
}

#[test]
fn a_creature_spawned_on_a_surface_stands_there() {
    let mut world = shelved_world();

    let id = world
        .spawn_creature(at(0.0, 0.0, 1.5), stepping(0.5))
        .expect("the shelf's top is free");

    assert_eq!(elevation_of(&world, id), 1.5);
    assert!(world.creatures.get(&id).is_some_and(|c| c.motion.on_ground));
}

#[test]
fn a_creature_spawned_in_the_air_falls_to_the_surface_below() {
    let mut world = high_shelved_world();

    let id = world
        .spawn_creature(at(0.0, 0.0, 0.3), stepping(0.5))
        .expect("the space under the shelf is free");
    for _ in 0..30 {
        world.step();
    }

    assert_eq!(elevation_of(&world, id), 0.0);
}

#[test]
fn a_ceiling_lower_than_the_body_stops_a_spawn() {
    let mut world = shelved_world();

    // The shelf's underside at 1 m is below a 1.8 m head standing on the floor.
    let result = world.spawn_creature(at(0.0, 0.0, 0.0), stepping(0.5));

    assert_eq!(result, Err(SpawnError::NoRoom));
}

#[test]
fn a_creature_keeps_its_x_and_y() {
    let mut world = floored_world();

    let id = world
        .spawn_creature(at(2.5, -3.25, 0.1), stepping(0.5))
        .expect("the floor is within reach");
    let feet = world.position_of(id).expect("the creature exists");

    assert_eq!((feet.x.metres(), feet.y.metres()), (2.5, -3.25));
}

#[test]
fn stepping_leaves_creatures_where_they_stand() {
    let mut world = floored_world();
    let id = world
        .spawn_creature(at(0.0, 0.0, 0.0), stepping(0.5))
        .expect("the floor is within reach");
    let before = world.position_of(id);

    world.step();

    assert_eq!(world.position_of(id), before);
}
