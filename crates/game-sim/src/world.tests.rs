#![expect(
    clippy::float_cmp,
    reason = "every surface here lies on a grid point, so elevations are exact"
)]

use super::{Acuity, EntityId, Physique, SenseAbility, SpawnError, Terrain, World};
use crate::{
    materials::test_table::soil,
    motion::Speed,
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
        height: distance(1.8),
        step_height: distance(step_height),
        walking_speed: Speed::from_metres_per_second(1.5).expect("test value is a valid speed"),
        radius: distance(0.25),
        touch: SenseAbility {
            acuity: Acuity::new(std::num::NonZeroU16::MIN),
        },
        sight: SenseAbility {
            acuity: Acuity::new(std::num::NonZeroU16::MIN),
        },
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
fn a_spawn_with_no_ground_uses_up_no_id() {
    let mut world = floored_world();

    let failed = world.spawn_creature(at(0.0, 0.0, 3.0), stepping(0.5));
    let next = world.spawn_creature(at(0.0, 0.0, 0.0), stepping(0.5));

    assert_eq!(failed, Err(SpawnError::NoGround));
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
fn no_ground_is_reported_before_running_out_of_ids() {
    let mut world = floored_world();
    world.next_id = u64::MAX;

    let spawned = world.spawn_creature(at(50.0, 50.0, 0.0), stepping(0.5));

    assert_eq!(spawned, Err(SpawnError::NoGround));
}

#[test]
fn a_creature_spawned_just_below_the_floor_rises_onto_it() {
    let mut world = floored_world();

    let id = world
        .spawn_creature(at(0.0, 0.0, -0.3), stepping(0.5))
        .expect("the floor is within reach");

    assert_eq!(elevation_of(&world, id), 0.0);
}

#[test]
fn ground_exactly_one_step_away_is_within_reach() {
    let mut world = floored_world();

    let above = world.spawn_creature(at(0.0, 0.0, 0.5), stepping(0.5));
    let below = world.spawn_creature(at(1.0, 0.0, -0.5), stepping(0.5));

    assert!(above.is_ok(), "0.5 m above the floor: {above:?}");
    assert!(below.is_ok(), "0.5 m below the floor: {below:?}");
}

#[test]
fn ground_just_past_one_step_is_out_of_reach() {
    let mut world = floored_world();
    let just_past = f64::from_bits(0.5_f64.to_bits() + 1);

    let spawned = world.spawn_creature(at(0.0, 0.0, just_past), stepping(0.5));

    assert_eq!(spawned, Err(SpawnError::NoGround));
}

#[test]
fn of_two_surfaces_in_reach_the_creature_stands_on_the_higher() {
    let mut world = shelved_world();

    // 0.8 m above the floor and 0.7 m below the shelf's top: both within 1 m.
    let id = world
        .spawn_creature(at(0.0, 0.0, 0.8), stepping(1.0))
        .expect("both surfaces are within reach");

    assert_eq!(elevation_of(&world, id), 1.5);
}

#[test]
fn a_higher_surface_out_of_reach_is_passed_over_for_one_in_reach() {
    let mut world = high_shelved_world();

    let id = world
        .spawn_creature(at(0.0, 0.0, 0.2), stepping(0.5))
        .expect("the floor is within reach");

    assert_eq!(elevation_of(&world, id), 0.0);
}

#[test]
fn a_ceiling_lower_than_the_body_stops_a_spawn() {
    let mut world = shelved_world();

    // The floor is within reach, but the shelf's underside at 1 m is below a 1.8 m head.
    let result = world.spawn_creature(at(0.0, 0.0, 0.2), stepping(0.5));

    assert_eq!(result, Err(SpawnError::NoGround));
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
