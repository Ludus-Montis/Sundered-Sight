use super::{Mantle, between, catch, climb, heads_into};
use crate::{
    intent::Intent,
    materials::test_table::soil,
    motion::{Force, Mass, Speed, TurnRate},
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
    terrain::Terrain,
    world::{Capsule, Creature, Physique, Trial, body_contact},
};

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let c = |m| WorldCoordinate::from_metres(m).expect("test value is a coordinate");
    WorldPosition::new(c(x), c(y), c(z))
}

fn near(found: WorldPosition, (x, y, z): (f64, f64, f64)) -> bool {
    (found.x.metres() - x).abs() < 1e-9
        && (found.y.metres() - y).abs() < 1e-9
        && (found.z.metres() - z).abs() < 1e-9
}

fn way(x: f64, y: f64) -> Direction {
    Direction::from_components(x, y, 0.0).expect("test value is a direction")
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a distance")
}

/// The repository's biped, for the creature's body; its movement is `physique`'s.
fn biped() -> anatomy::Body {
    body_file::biped(
        distance(1.8),
        Mass::from_kilograms(80.0).expect("test value is a mass"),
        &[],
    )
    .expect("the repository's biped builds")
}

fn physique() -> Physique {
    Physique {
        capsule: Capsule {
            height: distance(1.8),
            radius: distance(0.25),
            mass: Mass::from_kilograms(80.0).expect("test value is a mass"),
            step_height: WorldDistance::from_metres(0.504).expect("test value is a distance"),
        },
        walking_speed: Speed::from_metres_per_second(1.5).expect("test value is a speed"),
        running_speed: Speed::from_metres_per_second(3.0).expect("test value is a speed"),
        strength: Force::from_newtons(500.0).expect("test value is a force"),
        turn_rate: TurnRate::from_turns_per_second(1.0).expect("test value is a turn rate"),
        legs: WorldDistance::from_metres(0.9).expect("test value is a distance"),
        tuck: WorldDistance::from_metres(0.315).expect("test value is a distance"),
        mantle_reach: WorldDistance::from_metres(1.08).expect("test value is a distance"),
        senses: std::collections::BTreeMap::new(),
    }
}

/// A floor at 0 m, and a ledge east of x 1 m with its top at 1 m.
fn ledge() -> Terrain {
    let mut terrain = Terrain::new(distance(0.25)).expect("test spacing is valid");
    for (min, max) in [
        ((-5.0, -5.0, -1.0), (5.0, 5.0, 0.0)),
        ((1.0, -5.0, 0.0), (5.0, 5.0, 1.0)),
    ] {
        let bounds =
            WorldBounds::new(at(min.0, min.1, min.2), at(max.0, max.1, max.2)).expect("ordered");
        terrain
            .fill(bounds, soil())
            .expect("test fills have volume");
    }
    terrain
}

/// A creature in the air at `feet`, meaning to move east, against the ledge.
fn in_the_air_at(terrain: &Terrain, feet: WorldPosition) -> Creature {
    let mut creature = Creature::fresh(terrain, feet, (biped(), physique()), Trial::default())
        .expect("free space");
    creature.motion.on_ground = false;
    creature.intent = Intent::Move(way(1.0, 0.0));
    creature
}

/// What the creature's side meets moving east from `feet`.
fn pressing_east(terrain: &Terrain, feet: WorldPosition) -> body_contact::Pressing {
    let extent = physique().capsule.extent(WorldDistance::ZERO);
    body_contact::blocking_in_air(terrain, feet, extent, way(1.0, 0.0)).expect("the ledge")
}

// Answers to #203's mutants.

#[test]
fn a_climb_rises_first_then_moves_over() {
    let mantle = Mantle {
        from: at(1.0, 1.0, 1.0),
        onto: at(2.0, 3.0, 2.0),
        done: 0,
        ticks: 10,
    };

    let rising = between(mantle, 0.35).expect("in the world");
    let over = between(mantle, 0.85).expect("in the world");

    assert!(
        near(rising, (1.0, 1.0, 1.5)),
        "half way up, not yet over: {rising:?}"
    );
    assert!(
        near(over, (1.5, 2.0, 2.0)),
        "up, and half way over: {over:?}"
    );
}

#[test]
fn a_climb_goes_by_the_share_of_its_ticks_done() {
    let terrain = ledge();
    let mut creature = in_the_air_at(&terrain, at(0.0, 0.0, 0.0));
    creature.mantle = Some(Mantle {
        from: at(0.0, 0.0, 0.0),
        onto: at(1.0, 0.0, 1.0),
        done: 0,
        ticks: 10,
    });

    for _ in 0..5 {
        assert!(climb(&mut creature), "the climb takes the tick");
    }

    let rose = 0.5 / 0.7;
    assert!(
        near(creature.motion.position, (0.0, 0.0, rose)),
        "{:?}",
        creature.motion.position
    );
}

#[test]
fn a_move_heads_into_solid_only_with_a_part_towards_it() {
    let into = way(0.6, 0.8);

    assert!(heads_into(way(1.0, 0.0), into));
    assert!(heads_into(way(0.6, 0.8), into));
    assert!(!heads_into(way(-1.0, 0.0), into));
    assert!(
        !heads_into(way(0.8, -0.6), into),
        "square to it, along the wall"
    );
    assert!(!heads_into(way(0.0, 1.0), way(1.0, 0.0)));
}

#[test]
fn a_catch_stands_the_body_two_radii_on_over_the_ledge() {
    let terrain = ledge();
    let feet = at(0.7, 0.0, 0.5);
    let mut creature = in_the_air_at(&terrain, feet);

    catch(
        &terrain,
        &mut creature,
        pressing_east(&terrain, at(0.75, 0.0, 0.5)),
    );

    let mantle = creature.mantle.expect("it caught the ledge");
    assert!(
        near(mantle.onto, (0.7 + 0.5, 0.0, 1.0)),
        "{:?}",
        mantle.onto
    );
    assert!(creature.motion.mantling);
}

#[test]
fn nothing_is_caught_on_the_ground_or_while_climbing() {
    let terrain = ledge();
    let mut standing = in_the_air_at(&terrain, at(0.7, 0.0, 0.5));
    standing.motion.on_ground = true;
    let mut climbing = in_the_air_at(&terrain, at(0.7, 0.0, 0.5));
    let under_way = Mantle {
        from: at(0.7, 0.0, 0.5),
        onto: at(1.2, 0.0, 1.0),
        done: 5,
        ticks: 24,
    };
    climbing.mantle = Some(under_way);
    let pressing = pressing_east(&terrain, at(0.75, 0.0, 0.5));

    catch(&terrain, &mut standing, pressing);
    catch(&terrain, &mut climbing, pressing);

    assert!(standing.mantle.is_none(), "on the ground, no catch");
    assert_eq!(
        climbing.mantle,
        Some(under_way),
        "a climb under way isn't started again"
    );
}

#[test]
fn a_catch_to_the_north_stands_the_body_two_radii_north() {
    let mut terrain = Terrain::new(distance(0.25)).expect("test spacing is valid");
    for (min, max) in [
        ((-5.0, -5.0, -1.0), (5.0, 5.0, 0.0)),
        ((-5.0, 1.0, 0.0), (5.0, 5.0, 1.0)),
    ] {
        let bounds =
            WorldBounds::new(at(min.0, min.1, min.2), at(max.0, max.1, max.2)).expect("ordered");
        terrain
            .fill(bounds, soil())
            .expect("test fills have volume");
    }
    let mut creature = in_the_air_at(&terrain, at(0.0, 0.7, 0.5));
    creature.intent = Intent::Move(way(0.0, 1.0));
    let extent = physique().capsule.extent(WorldDistance::ZERO);
    let pressing =
        body_contact::blocking_in_air(&terrain, at(0.0, 0.75, 0.5), extent, way(0.0, 1.0))
            .expect("the ledge");

    catch(&terrain, &mut creature, pressing);

    let mantle = creature.mantle.expect("it caught the ledge");
    assert!(
        near(mantle.onto, (0.0, 0.7 + 0.5, 1.0)),
        "{:?}",
        mantle.onto
    );
}
