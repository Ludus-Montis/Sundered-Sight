//! Spec 0004 R1 and R5–R8: a character in the room (`specs/0004-a-character-in-the-room.md`).
//! Also spec 0006 (3a.2) R6: the world reports its creatures, for the senses; (3a.4) R1: it
//! reports its terrain, which a fill through the world changes.
//!
//! Written before the implementation. Every terrain here has a soil floor with its top at
//! 0 m, spanning x and y from -10 m to 10 m, with a grid spacing of 0.5 m. The creature
//! starts at the origin and walks along +x, where each test puts its feature from x = 2 m.
//! The creature is 1.8 m tall, steps up to 0.5 m, and walks at 1.5 m/s: 0.05 m a tick.
//! Positions are compared within `TOLERANCE`, except in the determinism test.
//!
//! Spec 0130, 3b.2 R2: the body has a radius, 0.25 m here (Decision 0130-3), so it stops
//! a radius short of a wall; the gap tests use a wider body, so their gaps are well above the
//! grid spacing.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use game_sim::materials::{
    Appearance, Fraction, Hardness, MaterialEntry, MaterialId, Materials, SrgbColour, Substance,
};
use game_sim::{
    intent::Intent,
    terrain::Terrain,
    world::{Acuity, Capsule, EntityId, Physique, SenseAbility, SpawnError, World, WorldError},
};
use quantities::{
    motion::{Force, Mass, Speed, TurnRate},
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
    time::{SimDuration, SimTime},
};
use sense_kind::SenseKind;
use std::num::NonZeroU16;

/// The materials these tests fill with, soil and rock, from one table (spec 0130, 3b.1 R2).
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
            ("grey-stone".to_owned(), appearance(0xc7, 0xc7, 0xbd)),
        ],
        vec![
            ("soil".to_owned(), entry(0.5, "earth")),
            ("rock".to_owned(), entry(6.0, "grey-stone")),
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

const TOLERANCE: f64 = 1e-9;
const SPACING: f64 = 0.5;
/// How far the creature walks in one tick: 1.5 m/s for 1/30 s.
const TICK_TRAVEL: f64 = 0.05;
/// Where each test's feature (step, wall, ledge, ceiling) begins.
const FEATURE_X: f64 = 2.0;
/// The body's radius: it never comes nearer a wall than this.
const RADIUS: f64 = 0.25;

fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).expect("test value is a coordinate")
}

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a distance")
}

fn direction(x: f64, y: f64, z: f64) -> Direction {
    Direction::from_components(x, y, z).expect("test value is a direction")
}

/// The body these tests walk: strong enough to reach its walking speed within its first tick
/// (spec 0184, 4.1 point 8), so slice 2's and 3b's rules are tested as they were written.
fn physique() -> Physique {
    Physique {
        capsule: Capsule {
            height: distance(1.8),
            radius: distance(RADIUS),
            mass: Mass::from_kilograms(80.0).expect("test value is a mass"),
        },
        walking_speed: Speed::from_metres_per_second(1.5).expect("test value is a speed"),
        running_speed: Speed::from_metres_per_second(3.0).expect("test value is a speed"),
        strength: Force::from_newtons(1e9).expect("test value is a force"),
        turn_rate: TurnRate::from_turns_per_second(1.0).expect("test value is a turn rate"),
        senses: [SenseKind::Touch, SenseKind::Sight]
            .into_iter()
            .map(|sense| (sense, acuity_of_four()))
            .collect(),
    }
}

fn acuity_of_four() -> SenseAbility {
    SenseAbility {
        acuity: Acuity::new(NonZeroU16::new(4).expect("4 is not zero")),
    }
}

/// Fills the box from `min` to `max` with `material`.
fn fill(terrain: &mut Terrain, min: (f64, f64, f64), max: (f64, f64, f64), material: MaterialId) {
    let region = WorldBounds::new(at(min.0, min.1, min.2), at(max.0, max.1, max.2))
        .expect("test bounds are ordered");
    terrain
        .fill(region, material)
        .expect("test fills have volume");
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
        soil(),
    );
    terrain
}

/// The floor with a rock block across the path, from x = 2 m to `end_x`, between `bottom`
/// and `top`. A low step reaches down into the floor: a block thinner than the grid spacing
/// loses its shape (Decision 0005).
fn floor_with_block(end_x: f64, bottom: f64, top: f64) -> Terrain {
    let mut terrain = floor();
    fill(
        &mut terrain,
        (FEATURE_X, -3.0, bottom),
        (end_x, 3.0, top),
        rock(),
    );
    terrain
}

/// A world on `terrain`, with one creature spawned at the origin.
fn world_with_creature(terrain: Terrain) -> (World, EntityId) {
    let mut world = World::new(terrain, materials());
    let creature = world
        .spawn_creature(at(0.0, 0.0, 0.0), physique())
        .expect("the origin has ground");
    (world, creature)
}

fn walk(world: &mut World, creature: EntityId, towards: Direction, steps: u32) {
    world
        .set_intent(creature, Intent::Move(towards))
        .expect("the creature exists");
    run(world, steps);
}

fn run(world: &mut World, steps: u32) {
    for _ in 0..steps {
        world.step();
    }
}

fn position(world: &World, creature: EntityId) -> (f64, f64, f64) {
    let feet = world.position_of(creature).expect("the creature exists");
    (feet.x.metres(), feet.y.metres(), feet.z.metres())
}

fn assert_near(actual: (f64, f64, f64), expected: (f64, f64, f64)) {
    let close = (actual.0 - expected.0).abs() <= TOLERANCE
        && (actual.1 - expected.1).abs() <= TOLERANCE
        && (actual.2 - expected.2).abs() <= TOLERANCE;
    assert!(close, "expected about {expected:?}, got {actual:?}");
}

/// Asserts the creature stopped on the floor just short of `FEATURE_X`: no further back
/// than one tick's travel plus one grid spacing, where the feature's edge rounds off.
fn assert_stopped_at_the_feature(world: &World, creature: EntityId) {
    let (x, y, z) = position(world, creature);
    let nearest = FEATURE_X - TICK_TRAVEL - SPACING;

    assert!(
        (nearest..=FEATURE_X + TOLERANCE).contains(&x),
        "expected to stop between {nearest} and {FEATURE_X} m, stopped at {x} m"
    );
    assert_near((0.0, y, z), (0.0, 0.0, 0.0));
}

fn east() -> Direction {
    direction(1.0, 0.0, 0.0)
}

// R1 (the world's clock): time advances in whole ticks, one per step.

#[test]
fn a_new_world_starts_at_the_start_of_time() {
    assert_eq!(World::new(floor(), materials()).now(), SimTime::START);
}

#[test]
fn each_step_advances_the_world_by_one_tick() {
    let mut world = World::new(floor(), materials());

    run(&mut world, 3);

    assert_eq!(world.now(), SimTime::START + SimDuration::from_ticks(3));
}

// R5: A creature spawns in free space and falls onto the ground (spec 0184, 4.1 point 1; #57).

#[test]
fn a_creature_spawned_just_above_the_floor_falls_onto_it() {
    let mut world = World::new(floor(), materials());

    let creature = world
        .spawn_creature(at(1.0, -2.0, 0.3), physique())
        .expect("the space is free");
    run(&mut world, 30);

    assert_near(position(&world, creature), (1.0, -2.0, 0.0));
}

#[test]
fn each_creature_gets_its_own_id() {
    let mut world = World::new(floor(), materials());

    let first = world.spawn_creature(at(0.0, 0.0, 0.0), physique());
    let second = world.spawn_creature(at(1.0, 0.0, 0.0), physique());

    assert_ne!(first, second);
}

/// An id from a world with two creatures is unknown to a world built the same way with
/// one: ids are deterministic, so the one world's only id is the other's first.
fn unknown_id_and_world() -> (EntityId, World) {
    let (mut other, _) = world_with_creature(floor());
    let unknown = other
        .spawn_creature(at(1.0, 0.0, 0.0), physique())
        .expect("the floor is within reach");
    let (world, _) = world_with_creature(floor());
    (unknown, world)
}

#[test]
fn an_unknown_id_has_no_position() {
    let (unknown, world) = unknown_id_and_world();

    assert_eq!(world.position_of(unknown), None);
}

#[test]
fn an_unknown_id_cannot_be_given_an_intent() {
    let (unknown, mut world) = unknown_id_and_world();

    let result = world.set_intent(unknown, Intent::Move(east()));

    assert_eq!(result, Err(WorldError::UnknownEntity));
}

// R6: A walking creature moves at its speed, and keeps walking until told otherwise.

#[test]
fn a_walking_creature_moves_at_its_walking_speed() {
    let (mut world, creature) = world_with_creature(floor());

    walk(&mut world, creature, east(), 30);

    assert_near(position(&world, creature), (1.5, 0.0, 0.0));
}

#[test]
fn a_creature_stands_still_until_told_to_walk() {
    let (mut world, creature) = world_with_creature(floor());

    run(&mut world, 30);

    assert_near(position(&world, creature), (0.0, 0.0, 0.0));
}

#[test]
fn an_intent_lasts_until_it_is_replaced() {
    let (mut world, creature) = world_with_creature(floor());

    walk(&mut world, creature, east(), 10);
    world
        .set_intent(creature, Intent::Stop)
        .expect("the creature exists");
    run(&mut world, 10);

    assert_near(position(&world, creature), (0.5, 0.0, 0.0));
}

#[test]
fn only_the_horizontal_part_of_a_direction_moves_a_creature() {
    let (mut world, creature) = world_with_creature(floor());

    walk(&mut world, creature, direction(0.6, 0.0, 0.8), 30);

    assert_near(position(&world, creature), (1.5, 0.0, 0.0));
}

#[test]
fn walking_straight_up_goes_nowhere() {
    let (mut world, creature) = world_with_creature(floor());

    walk(&mut world, creature, direction(0.0, 0.0, 1.0), 30);

    assert_near(position(&world, creature), (0.0, 0.0, 0.0));
}

// R7: The creature follows the ground, within its step height and headroom.

#[test]
fn a_creature_walks_up_a_low_step_and_stands_on_it() {
    let (mut world, creature) = world_with_creature(floor_with_block(6.0, -1.0, 0.25));

    walk(&mut world, creature, east(), 80);

    assert_near(position(&world, creature), (4.0, 0.0, 0.25));
}

#[test]
fn a_creature_walks_back_down_a_low_step() {
    let (mut world, creature) = world_with_creature(floor_with_block(6.0, -1.0, 0.25));

    walk(&mut world, creature, east(), 80);
    walk(&mut world, creature, direction(-1.0, 0.0, 0.0), 80);

    assert_near(position(&world, creature), (0.0, 0.0, 0.0));
}

#[test]
fn a_wall_higher_than_a_step_stops_a_creature() {
    let (mut world, creature) = world_with_creature(floor_with_block(3.0, 0.0, 1.0));

    walk(&mut world, creature, east(), 100);

    assert_stopped_at_the_feature(&world, creature);
}

#[test]
fn a_creature_walking_off_a_drop_deeper_than_a_step_falls() {
    let mut terrain = empty_terrain();
    fill(
        &mut terrain,
        (-10.0, -10.0, -1.0),
        (FEATURE_X, 10.0, 0.0),
        soil(),
    );
    fill(
        &mut terrain,
        (FEATURE_X, -10.0, -2.0),
        (10.0, 10.0, -1.0),
        soil(),
    );
    let (mut world, creature) = world_with_creature(terrain);

    walk(&mut world, creature, east(), 100);

    // A drop deeper than a step is no longer refused: it falls (spec 0184, 4.1 point 1).
    let (x, _, z) = position(&world, creature);
    assert!(x > FEATURE_X, "it walked off, at {x} m");
    assert_near((0.0, 0.0, z), (0.0, 0.0, -1.0));
}

#[test]
fn a_ceiling_lower_than_a_creature_stops_it() {
    let (mut world, creature) = world_with_creature(floor_with_block(6.0, 1.5, 2.5));

    walk(&mut world, creature, east(), 100);

    assert_stopped_at_the_feature(&world, creature);
}

#[test]
fn a_creature_walks_under_a_ceiling_higher_than_itself() {
    let (mut world, creature) = world_with_creature(floor_with_block(6.0, 2.5, 3.5));

    walk(&mut world, creature, east(), 80);

    assert_near(position(&world, creature), (4.0, 0.0, 0.0));
}

#[test]
fn under_an_overhang_out_of_reach_a_creature_stays_on_the_floor() {
    // The overhang's top, at 2.25 m, is a surface in the same column as the floor.
    let (mut world, creature) = world_with_creature(floor_with_block(6.0, 2.0, 2.25));

    walk(&mut world, creature, east(), 80);

    let (_, _, z) = position(&world, creature);
    assert!(
        z.abs() <= TOLERANCE,
        "expected to stay on the floor, at {z} m"
    );
}

// R8: The simulation is deterministic.

/// The floor with a low step and a wall, and one creature walking a fixed route of
/// three legs over 300 steps.
fn walk_the_route() -> (World, EntityId) {
    let mut terrain = floor_with_block(6.0, -1.0, 0.25);
    fill(&mut terrain, (-4.0, 4.0, 0.0), (4.0, 5.0, 2.0), rock());
    let (mut world, creature) = world_with_creature(terrain);
    walk(&mut world, creature, direction(1.0, 1.0, 0.0), 100);
    walk(&mut world, creature, direction(-1.0, 0.5, 0.0), 100);
    walk(&mut world, creature, direction(0.3, -1.0, 0.0), 100);
    (world, creature)
}

#[test]
fn the_same_intents_give_the_same_positions() {
    let (first, first_creature) = walk_the_route();
    let (second, second_creature) = walk_the_route();

    assert_eq!(first.now(), second.now());
    assert_eq!(
        first.position_of(first_creature),
        second.position_of(second_creature)
    );
}

// R6 (spec 0006, 3a.2): The world reports its creatures, for the senses (Decision 0086-1).

#[test]
fn the_world_reports_every_creature_where_it_stands_in_id_order() {
    let (mut world, first) = world_with_creature(floor());
    let second = world
        .spawn_creature(at(2.0, 1.0, 0.0), physique())
        .expect("the floor is within reach");
    let stand = |creature| world.position_of(creature).expect("the creature exists");

    let reported: Vec<(EntityId, WorldPosition)> = world.creatures().collect();

    assert!(first < second);
    assert_eq!(
        reported,
        vec![(first, stand(first)), (second, stand(second))]
    );
}

#[test]
fn an_empty_world_reports_no_creatures() {
    assert_eq!(World::new(floor(), materials()).creatures().count(), 0);
}

#[test]
fn each_creature_has_its_own_number() {
    let (mut world, first) = world_with_creature(floor());
    let second = world
        .spawn_creature(at(2.0, 1.0, 0.0), physique())
        .expect("the floor is within reach");

    assert_eq!(first.number(), first.number());
    assert_ne!(first.number(), second.number());
}

// Spec 0006, 3a.4 R1: the world reports its terrain, and a fill through it changes it.

#[test]
fn the_world_reports_its_terrain() {
    let world = World::new(floor(), materials());
    assert_eq!(world.terrain().sample(at(0.0, 0.0, -0.5)), Some(soil()));
    assert_eq!(world.terrain().sample(at(0.0, 0.0, 1.0)), None);
}

#[test]
fn filling_the_world_changes_its_terrain() {
    let mut world = World::new(floor(), materials());
    let before = world.terrain().revision();
    let block =
        WorldBounds::new(at(2.0, -1.0, 0.0), at(3.0, 1.0, 1.0)).expect("test bounds are ordered");

    world.fill(block, rock()).expect("test fills have volume");

    assert_eq!(world.terrain().sample(at(2.5, 0.0, 0.5)), Some(rock()));
    assert!(world.terrain().revision() > before);
}

// --- Spec 0006 (3a.5) R8: the world's errors say why ---

/// What an error says, through `std::error::Error` as a caller holds it.
fn reason(error: &dyn std::error::Error) -> String {
    error.to_string()
}

#[test]
fn the_worlds_errors_say_why() {
    for (error, says) in [
        (reason(&SpawnError::NoRoom), "room"),
        (reason(&SpawnError::NoIdsLeft), "ids"),
        (reason(&WorldError::UnknownEntity), "entity"),
    ] {
        assert!(error.contains(says), "{error:?} says {says:?}");
    }
}

// Spec 0130, 3b.2 R2: the body has a radius.

/// The floor with a rock wall 2 m high across the path from x = 2 m to 3 m, open for `gap`
/// metres either side of y = 0.
fn floor_with_gap(gap: f64) -> Terrain {
    let mut terrain = floor();
    let half = gap / 2.0;
    fill(
        &mut terrain,
        (FEATURE_X, -6.0, 0.0),
        (3.0, -half, 2.0),
        rock(),
    );
    fill(
        &mut terrain,
        (FEATURE_X, half, 0.0),
        (3.0, 6.0, 2.0),
        rock(),
    );
    terrain
}

/// A world on `terrain` with one creature at the origin, `radius` round.
fn world_with_body(terrain: Terrain, radius: f64) -> (World, EntityId) {
    let mut world = World::new(terrain, materials());
    let creature = world
        .spawn_creature(at(0.0, 0.0, 0.0), {
            let body = physique();
            Physique {
                capsule: Capsule {
                    radius: distance(radius),
                    ..body.capsule
                },
                ..body
            }
        })
        .expect("the origin has ground");
    (world, creature)
}

#[test]
fn the_body_stops_at_a_wall_by_its_radius() {
    let (mut world, creature) = world_with_creature(floor_with_block(3.0, 0.0, 1.0));

    walk(&mut world, creature, east(), 100);

    let (x, y, z) = position(&world, creature);
    let farthest = FEATURE_X - RADIUS;
    let nearest = farthest - TICK_TRAVEL - SPACING;
    assert!(
        (nearest..=farthest + TOLERANCE).contains(&x),
        "expected its centre to stop between {nearest} and {farthest} m, stopped at {x} m"
    );
    assert_near((0.0, y, z), (0.0, 0.0, 0.0));
}

#[test]
fn a_gap_as_wide_as_the_body_is_walked_through() {
    // A body 1.2 m across, through a gap of 2 m.
    let (mut world, creature) = world_with_body(floor_with_gap(2.0), 0.6);

    walk(&mut world, creature, east(), 100);

    let (x, _, _) = position(&world, creature);
    assert!(
        x > 3.0,
        "expected to walk through the gap, stopped at {x} m"
    );
}

#[test]
fn a_gap_narrower_than_the_body_blocks() {
    // A body 1.2 m across, at a gap of 1 m.
    let (mut world, creature) = world_with_body(floor_with_gap(1.0), 0.6);

    walk(&mut world, creature, east(), 100);

    let (x, _, _) = position(&world, creature);
    assert!(x < FEATURE_X, "expected the gap to block, walked to {x} m");
}

// Spec 0130, 3b.3a R11: sight has an acuity (Decision 0130-4).

#[test]
fn a_creature_sees_with_its_acuity() {
    let (world, creature) = world_with_creature(floor());
    assert_eq!(
        world.ability(creature, SenseKind::Sight),
        Some(acuity_of_four())
    );

    let (unknown, world) = unknown_id_and_world();
    assert_eq!(world.ability(unknown, SenseKind::Sight), None);
}

// #169 fix 7 (Decision 0169-6): a creature has the senses its physique gives it, each by
// kind, and lacks any other.

#[test]
fn a_creature_lacks_a_sense_its_physique_does_not_give() {
    let (world, creature) = world_with_creature(floor());
    assert_eq!(world.ability(creature, SenseKind::Echolocation), None);

    let mut world = World::new(floor(), materials());
    let blind = Physique {
        senses: [(SenseKind::Touch, acuity_of_four())].into_iter().collect(),
        ..physique()
    };
    let creature = world
        .spawn_creature(at(0.0, 0.0, 0.0), blind)
        .expect("the origin has ground");
    assert_eq!(world.ability(creature, SenseKind::Sight), None);
    assert_eq!(
        world.ability(creature, SenseKind::Touch),
        Some(acuity_of_four())
    );
}

// Spec 0130, 3b.3a R12: the body slides along what it meets (Decision 0130-4 point 5).

/// The floor with a rock wall 2 m high and 1 m thick along x = 2 m, from y = -9 m to 9 m.
fn floor_with_long_wall() -> Terrain {
    let mut terrain = floor();
    fill(
        &mut terrain,
        (FEATURE_X, -9.0, 0.0),
        (3.0, 9.0, 2.0),
        rock(),
    );
    terrain
}

/// The nearest the body's centre may come to the wall at x = 2 m, and the farthest back it
/// may stop: a tick's travel and a grid spacing short of that.
fn against_the_wall() -> std::ops::RangeInclusive<f64> {
    let farthest = FEATURE_X - RADIUS;
    farthest - TICK_TRAVEL - SPACING..=farthest + TOLERANCE
}

#[test]
fn walking_at_an_angle_slides_along_a_wall() {
    let (mut world, creature) = world_with_creature(floor_with_long_wall());
    let north_east = direction(1.0, 1.0, 0.0);

    // At 0.05 m a tick, 45° from the wall, it reaches the wall within 50 ticks.
    walk(&mut world, creature, north_east, 80);
    let (x, before, _) = position(&world, creature);
    assert!(against_the_wall().contains(&x), "at the wall, x = {x} m");

    let ticks = 20;
    for _ in 0..ticks {
        world.step();
        let (x, _, _) = position(&world, creature);
        assert!(
            x <= FEATURE_X - RADIUS + TOLERANCE,
            "never nearer the wall than its radius: x = {x} m"
        );
    }
    let (x, after, z) = position(&world, creature);
    assert!(
        against_the_wall().contains(&x),
        "still at the wall, x = {x} m"
    );
    let along = after - before;
    let expected = f64::from(ticks) * TICK_TRAVEL * std::f64::consts::FRAC_1_SQRT_2;
    assert!(
        (along - expected).abs() <= expected * 0.1,
        "slid {along} m along the wall in {ticks} ticks, expected about {expected} m"
    );
    assert!(z.abs() <= TOLERANCE, "still on the floor, z = {z} m");
}

#[test]
fn walking_straight_at_a_wall_stops() {
    let (mut world, creature) = world_with_creature(floor_with_long_wall());

    walk(&mut world, creature, east(), 100);
    let first = position(&world, creature);
    run(&mut world, 20);

    assert_near(position(&world, creature), first);
    assert!(
        against_the_wall().contains(&first.0),
        "at the wall: {first:?}"
    );
    assert_near((0.0, first.1, first.2), (0.0, 0.0, 0.0));
}

#[test]
fn in_a_corner_the_body_stays() {
    // The long wall along x = 2 m, and a second wall along y = 2 m meeting it.
    let mut terrain = floor_with_long_wall();
    fill(
        &mut terrain,
        (-9.0, FEATURE_X, 0.0),
        (3.0, 3.0, 2.0),
        rock(),
    );
    let (mut world, creature) = world_with_creature(terrain);

    walk(&mut world, creature, direction(1.0, 1.0, 0.0), 150);
    let first = position(&world, creature);
    run(&mut world, 20);

    assert_near(position(&world, creature), first);
    assert!(
        against_the_wall().contains(&first.0) && against_the_wall().contains(&first.1),
        "held in the corner: {first:?}"
    );
}
