//! Spec 0006, 3a.2: sight of creatures (`specs/0006-the-split.md`).
//!
//! Written before the implementation. Every world here is a flat soil floor with its top at
//! 0 m. Tests tell creatures apart by where they stand, never by their ids, as perception
//! must; where a creature stands is read from `World::position_of`, the truth sight reports
//! exactly until slice 4. Since spec 0184's 4.2 (R24) sight no longer reports its own observer:
//! the character knows its own body by its body sense. Sight also sees the terrain (3a.4); these tests read only the
//! presences it reports, and its terrain is tested in `sight_of_terrain.rs`.
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail the test on invalid fixtures, or on a belief or observation of the wrong kind"
)]

use game_sim::materials::{
    Appearance, Fraction, Hardness, MaterialEntry, MaterialId, Materials, SrgbColour, Substance,
};
use std::collections::BTreeSet;
use std::num::NonZeroU16;

use game_sim::{
    intent::Intent,
    terrain::Terrain,
    world::{Acuity, EntityId, SenseAbility, SpawnError, Trial, World, WorldError},
};
use observation::{Noticed, Observation, PerceivedPosition, PresenceNumber, SenseKind};
use quantities::{
    motion::Mass,
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};
use senses::{Sense, Sight, observer_of};

/// The materials these tests fill with, soil and rock, from one table (spec 0130, 3b.1 R2);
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

fn senses() -> std::collections::BTreeMap<observation::SenseKind, SenseAbility> {
    [observation::SenseKind::Touch, observation::SenseKind::Sight]
        .into_iter()
        .map(|sense| {
            (
                sense,
                SenseAbility {
                    acuity: Acuity::new(NonZeroU16::new(4).expect("4 is not zero")),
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

/// A world with a soil floor from -10 m to 10 m on x and y, its top at 0 m.
fn floor_world() -> World {
    let mut terrain = Terrain::new(distance(0.5)).expect("test spacing is valid");
    let region = WorldBounds::new(at(-10.0, -10.0, -1.0), at(10.0, 10.0, 0.0))
        .expect("test bounds are ordered");
    terrain
        .fill(region, soil())
        .expect("test fills have volume");
    World::new(terrain, materials())
}

/// Spawns a creature standing on the floor at `x`, `y`.
fn spawn(world: &mut World, x: f64, y: f64) -> EntityId {
    unweighted(world, at(x, y, 0.0), senses()).expect("the floor is within reach")
}

fn walk(world: &mut World, id: EntityId, x: f64, y: f64) {
    let way = Direction::from_components(x, y, 0.0).expect("test value is a direction");
    world
        .set_intent(id, Intent::Move(way))
        .expect("the creature exists");
}

/// What sight reports of presences, in the order reported.
fn look(sight: &mut Sight, world: &World) -> Vec<Observation> {
    sight
        .observe(world)
        .expect("the observer exists")
        .into_iter()
        .filter(|o| matches!(o.noticed, Noticed::Presence { .. }))
        .collect()
}

fn truth(world: &World, id: EntityId) -> WorldPosition {
    world.position_of(id).expect("the creature exists")
}

fn number(observation: &Observation) -> PresenceNumber {
    let Noticed::Presence { number, .. } = observation.noticed else {
        panic!("only presences are numbered");
    };
    number
}

/// Where sight placed what it saw, and how far off that may be.
fn placed(observation: &Observation) -> (WorldPosition, WorldDistance) {
    let Noticed::Presence { position, .. } = observation.noticed else {
        panic!("only presences are placed");
    };
    let PerceivedPosition::At { at, precision } = position;
    (at, precision)
}

/// The one observation of whatever stands at `position`.
fn seen_at(observations: &[Observation], position: WorldPosition) -> &Observation {
    let mut found = observations.iter().filter(|o| placed(o).0 == position);
    let observation = found.next().expect("something is seen there");
    assert!(found.next().is_none(), "only one thing is seen there");
    observation
}

// R1: Sight reports every creature in the room but its observer, where it stands (spec 0184,
// 4.2 R24: the observer's own body is its body sense's).

#[test]
fn sight_doesnt_see_its_observer() {
    let mut world = floor_world();
    let creature = spawn(&mut world, 1.0, 2.0);

    let seen = look(&mut Sight::new(creature), &world);

    assert_eq!(seen, Vec::new(), "alone, it sees no one");
}

#[test]
fn a_creature_sees_every_creature_in_the_room() {
    let mut world = floor_world();
    let creatures = [
        spawn(&mut world, -3.0, 0.0),
        spawn(&mut world, 0.0, 0.0),
        spawn(&mut world, 3.0, 2.0),
    ];

    for observer in creatures {
        let seen = look(&mut Sight::new(observer), &world);

        assert_eq!(seen.len(), 2);
        for creature in creatures
            .into_iter()
            .filter(|&creature| creature != observer)
        {
            seen_at(&seen, truth(&world, creature));
        }
    }
}

#[test]
fn a_creature_is_seen_where_it_has_walked_to() {
    let mut world = floor_world();
    let observer = spawn(&mut world, 0.0, 0.0);
    let walker = spawn(&mut world, 3.0, 0.0);
    walk(&mut world, walker, 1.0, 0.0);
    for _ in 0..10 {
        world.step();
    }

    let seen = look(&mut Sight::new(observer), &world);

    assert_ne!(
        truth(&world, walker),
        at(3.0, 0.0, 0.0),
        "the walker has moved"
    );
    seen_at(&seen, truth(&world, walker));
}

// R2: An observation says who saw, by which sense, when, and how precisely.

#[test]
fn an_observation_says_who_saw_it_by_which_sense_and_when() {
    let mut world = floor_world();
    spawn(&mut world, -2.0, 0.0);
    let observer = spawn(&mut world, 2.0, 0.0);
    let mut sight = Sight::new(observer);

    for _ in 0..3 {
        for _ in 0..5 {
            world.step();
        }
        let seen = look(&mut sight, &world);

        assert_eq!(seen.len(), 1);
        for observation in &seen {
            assert_eq!(observation.observer, observer_of(observer));
            assert_eq!(observation.sense, SenseKind::Sight);
            assert_eq!(observation.when, world.now());
        }
    }
}

#[test]
fn sight_is_exact_and_reports_no_features() {
    let mut world = floor_world();
    let observer = spawn(&mut world, 0.0, 0.0);
    spawn(&mut world, 4.0, -1.5);

    for observation in look(&mut Sight::new(observer), &world) {
        assert_eq!(placed(&observation).1, distance(0.0));
        let Noticed::Presence { features, .. } = &observation.noticed else {
            panic!("only presences are looked at here");
        };
        assert!(features.is_empty());
    }
}

// R3: A creature keeps one presence number for each observer while it exists.

#[test]
fn a_creature_keeps_its_number_from_look_to_look() {
    let mut world = floor_world();
    let observer = spawn(&mut world, 0.0, 0.0);
    let bystander = spawn(&mut world, -3.0, 0.0);
    let walker = spawn(&mut world, 3.0, 0.0);
    walk(&mut world, walker, 0.0, 1.0);
    let mut sight = Sight::new(observer);
    let first = look(&mut sight, &world);
    let bystander_number = number(seen_at(&first, truth(&world, bystander)));
    let walker_number = number(seen_at(&first, truth(&world, walker)));

    for _ in 0..20 {
        world.step();
        let seen = look(&mut sight, &world);

        assert_eq!(
            number(seen_at(&seen, truth(&world, bystander))),
            bystander_number
        );
        assert_eq!(number(seen_at(&seen, truth(&world, walker))), walker_number);
    }
}

#[test]
fn each_creature_has_its_own_presence_number() {
    let mut world = floor_world();
    let observer = spawn(&mut world, 0.0, 0.0);
    spawn(&mut world, 2.0, 0.0);
    spawn(&mut world, -2.0, 1.0);

    let seen = look(&mut Sight::new(observer), &world);
    let numbers: BTreeSet<PresenceNumber> = seen.iter().map(number).collect();

    assert_eq!(numbers.len(), 2);
}

#[test]
fn a_creature_first_seen_later_has_a_greater_number() {
    let mut world = floor_world();
    let observer = spawn(&mut world, 0.0, 0.0);
    let first = spawn(&mut world, 4.0, 0.0);
    let mut sight = Sight::new(observer);
    look(&mut sight, &world);
    let newcomer = spawn(&mut world, -4.0, 0.0);

    let seen = look(&mut sight, &world);

    let first_number = number(seen_at(&seen, truth(&world, first)));
    let newcomer_number = number(seen_at(&seen, truth(&world, newcomer)));
    assert!(newcomer_number > first_number);
}

#[test]
fn observations_come_in_number_order() {
    let mut world = floor_world();
    let observer = spawn(&mut world, 0.0, 0.0);
    let mut sight = Sight::new(observer);
    look(&mut sight, &world);
    spawn(&mut world, 5.0, 5.0);
    spawn(&mut world, -5.0, -5.0);
    look(&mut sight, &world);
    spawn(&mut world, 1.0, -3.0);

    let seen = look(&mut sight, &world);
    let numbers: Vec<PresenceNumber> = seen.iter().map(number).collect();

    assert_eq!(numbers.len(), 3);
    assert!(numbers.windows(2).all(|pair| pair[0] < pair[1]));
}

// R4: Sight is deterministic.

/// Three creatures, one walking, looked at by the first after each of 30 steps; returns every look.
fn a_watched_walk() -> Vec<Vec<Observation>> {
    let mut world = floor_world();
    let observer = spawn(&mut world, 0.0, 0.0);
    let walker = spawn(&mut world, 2.0, 2.0);
    spawn(&mut world, -3.0, 1.0);
    walk(&mut world, walker, 1.0, -1.0);
    let mut sight = Sight::new(observer);
    (0..30)
        .map(|_| {
            world.step();
            look(&mut sight, &world)
        })
        .collect()
}

#[test]
fn the_same_world_gives_the_same_observations() {
    assert_eq!(a_watched_walk(), a_watched_walk());
}

// R5: Only a creature can see.

#[test]
fn an_unknown_creature_cannot_see() {
    let mut world = floor_world();
    spawn(&mut world, 0.0, 0.0);
    // Ids are deterministic, so the second creature of another world is unknown here.
    let mut other = floor_world();
    spawn(&mut other, 0.0, 0.0);
    let stranger = spawn(&mut other, 1.0, 0.0);

    assert_eq!(
        Sight::new(stranger).observe(&world),
        Err(WorldError::UnknownEntity)
    );
}
