//! Spec 0184 R22: the simulation keeps a body (`specs/0184-a-body.md`, 4.2; Decisions
//! 0184-13, 0184-15).
//!
//! Written before the implementation. Every creature has a body, the repository's own biped
//! from content (through `body-file`); its capsule and movement values are its body's, and each
//! step gives it an intended pose, made from the capsule's motion.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use std::{collections::BTreeMap, num::NonZeroU16};

use anatomy::{Body, Role, Side, Slider};
use game_sim::{
    intent::Intent,
    materials::{
        Appearance, Fraction, Hardness, MaterialEntry, MaterialId, Materials, SrgbColour, Substance,
    },
    terrain::Terrain,
    world::{Acuity, EntityId, Physique, SenseAbility, World},
};
use quantities::{
    motion::{Impulse, Mass},
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};
use sense_kind::SenseKind;

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a distance")
}

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let c = |m| WorldCoordinate::from_metres(m).expect("test value is a coordinate");
    WorldPosition::new(c(x), c(y), c(z))
}

fn body() -> Body {
    body_file::biped(
        distance(1.8),
        Mass::from_kilograms(80.0).expect("test value is a mass"),
        &[],
    )
    .expect("the repository's biped builds")
}

fn senses() -> BTreeMap<SenseKind, SenseAbility> {
    let ability = SenseAbility {
        acuity: Acuity::new(NonZeroU16::new(4).expect("4 is not zero")),
    };
    [(SenseKind::Touch, ability)].into_iter().collect()
}

fn materials() -> Materials {
    let substance = |hardness| Substance {
        hardness: Hardness::from_scale(hardness).expect("test hardness is on the scale"),
        roughness: Fraction::new(0.5).expect("test fraction lies from 0 to 1"),
        coarseness: Fraction::new(0.5).expect("test fraction lies from 0 to 1"),
        slipperiness: Fraction::new(0.2).expect("test fraction lies from 0 to 1"),
    };
    Materials::new(
        vec![(
            "earth".to_owned(),
            Appearance {
                colour: SrgbColour {
                    red: 0x9e,
                    green: 0x6b,
                    blue: 0x3d,
                },
                substance: substance(1.0),
            },
        )],
        vec![(
            "soil".to_owned(),
            MaterialEntry {
                substance: substance(1.0),
                appearance: "earth".to_owned(),
            },
        )],
    )
    .expect("the test materials are valid")
}

fn soil() -> MaterialId {
    materials()
        .material_named("soil")
        .expect("the test materials have soil")
}

fn world() -> World {
    let mut terrain = Terrain::new(distance(0.25)).expect("test spacing is valid");
    let floor = WorldBounds::new(at(-10.0, -10.0, -1.0), at(10.0, 10.0, 0.0))
        .expect("test bounds are ordered");
    terrain.fill(floor, soil()).expect("the floor has volume");
    World::new(terrain, materials())
}

fn standing() -> (World, EntityId) {
    let mut world = world();
    let creature = world
        .spawn_creature(at(0.0, 0.0, 0.0), body(), senses())
        .expect("the origin is free");
    (world, creature)
}

fn run(world: &mut World, ticks: u32) {
    for _ in 0..ticks {
        world.step();
    }
}

/// How far the upper chest leans from upright, in degrees.
fn chest_lean(world: &World, creature: EntityId) -> f64 {
    let body = world.body_of(creature).expect("the creature has a body");
    let pose = world.pose_of(creature).expect("the creature has a pose");
    let chest = body
        .part(Role::UpperChest)
        .expect("a biped has an upper chest");
    let turn = body
        .shape()
        .place(pose)
        .expect("the pose fits")
        .get(chest)
        .expect("placed")
        .turn;
    let up =
        turn.apply(quantities::spatial::WorldDisplacement::from_metres(0.0, 0.0, 1.0).expect("up"));
    up.x_metres()
        .hypot(up.y_metres())
        .atan2(up.z_metres())
        .to_degrees()
}

fn pelvis_height(world: &World, creature: EntityId) -> f64 {
    let body = world.body_of(creature).expect("the creature has a body");
    let pose = world.pose_of(creature).expect("the creature has a pose");
    let pelvis = body.part(Role::Pelvis).expect("a biped has a pelvis");
    body.shape()
        .place(pose)
        .expect("the pose fits")
        .get(pelvis)
        .expect("placed")
        .at
        .z_metres()
}

// R22: a creature's capsule and movement values are its body's.

#[test]
fn a_creature_moves_as_its_body_gives() {
    let (world, creature) = standing();
    let physique = world.physique_of(creature).expect("the creature exists");
    assert_eq!(*physique, Physique::of(&body(), senses()));
    let body = body();
    assert_eq!(physique.capsule.height, body.height());
    assert_eq!(physique.capsule.radius, body.capsule_radius());
    assert_eq!(physique.capsule.step_height, body.step_height());
    assert_eq!(physique.capsule.mass, body.mass());
    assert_eq!(physique.walking_speed, body.walking_speed());
    assert_eq!(physique.running_speed, body.running_speed());
    assert_eq!(physique.strength, body.strength());
    assert_eq!(physique.turn_rate, body.turn_rate());
    assert_eq!(physique.legs, body.leg_length());
    assert_eq!(physique.tuck, body.tuck());
    assert_eq!(physique.mantle_reach, body.mantle_reach());
    assert_eq!(world.body_of(creature), Some(&body));
}

#[test]
fn a_different_body_moves_differently() {
    let mut world = world();
    let long_legged = body_file::biped(
        distance(1.8),
        Mass::from_kilograms(80.0).expect("test value is a mass"),
        &[(Slider::LegLength, 1.1)],
    )
    .expect("the biped builds with longer legs");
    let (one, other) = (
        world
            .spawn_creature(at(0.0, 0.0, 0.0), body(), senses())
            .expect("free"),
        world
            .spawn_creature(at(3.0, 0.0, 0.0), long_legged, senses())
            .expect("free"),
    );
    let walking = |id| {
        world
            .physique_of(id)
            .expect("exists")
            .walking_speed
            .metres_per_second()
    };
    assert!(walking(other) > walking(one), "longer legs walk faster");
}

// R22: each step gives a creature a pose.

#[test]
fn each_step_poses_a_creature() {
    let (mut world, creature) = standing();
    let still = world
        .pose_of(creature)
        .expect("a spawned creature has a pose")
        .clone();
    world
        .set_intent(
            creature,
            Intent::Move(Direction::from_components(1.0, 0.0, 0.0).expect("east")),
        )
        .expect("the creature exists");
    run(&mut world, 15);
    assert_ne!(
        world.pose_of(creature).expect("it has a pose"),
        &still,
        "walking changes the pose"
    );
    let (mut other, _) = standing();
    let unknown = other
        .spawn_creature(at(2.0, 0.0, 0.0), body(), senses())
        .expect("free");
    assert_eq!(world.pose_of(unknown), None, "no creature has that id here");
    assert_eq!(world.body_of(unknown), None);
}

// R22: a push leans nothing; a held jump charges, and shows in the pose.

#[test]
fn a_push_leans_nothing() {
    let (mut pushed, creature) = standing();
    let (mut still, twin) = standing();
    run(&mut pushed, 30);
    run(&mut still, 30);
    pushed
        .push(
            creature,
            Impulse::from_newton_seconds(200.0, 0.0, 0.0).expect("test impulse"),
        )
        .expect("the creature exists");
    pushed.step();
    still.step();
    assert!(
        (chest_lean(&pushed, creature) - chest_lean(&still, twin)).abs() <= 1e-9,
        "the lean reads the legs' acceleration only"
    );
}

#[test]
fn a_held_jump_charges() {
    let (mut world, creature) = standing();
    let (mut still, twin) = standing();
    run(&mut world, 30);
    run(&mut still, 30);
    assert_eq!(world.charge_of(creature), None, "no jump held");
    world.begin_jump(creature).expect("the creature exists");
    run(&mut world, 4);
    run(&mut still, 4);
    let charge = world.charge_of(creature).expect("a jump is held");
    assert!(
        (charge - 0.5).abs() <= 1e-9,
        "half of the full hold: {charge}"
    );
    assert!(
        pelvis_height(&world, creature) < pelvis_height(&still, twin),
        "the crouch shows"
    );
}

#[test]
fn a_reset_keeps_the_body() {
    let (mut world, creature) = standing();
    world
        .reset_creature(creature, at(1.0, 1.0, 0.0))
        .expect("the place is free");
    assert_eq!(world.body_of(creature), Some(&body()));
}

// R22: a foot over a drop deeper than a step doesn't reach down for the ground below; the body
// stays on the ledge it stands on (the owner's playtest: the legs "freak out" at an edge).

/// The floor, with a ledge 2 m high north of the origin: its edge runs east and west.
fn ledge() -> World {
    let mut terrain = Terrain::new(distance(0.25)).expect("test spacing is valid");
    for (from, to) in [
        (at(-10.0, -10.0, -1.0), at(10.0, 10.0, 0.0)),
        (at(-10.0, 0.0, 0.0), at(10.0, 10.0, 2.0)),
    ] {
        let bounds = WorldBounds::new(from, to).expect("test bounds are ordered");
        terrain.fill(bounds, soil()).expect("the fill has volume");
    }
    World::new(terrain, materials())
}

/// The pelvis's height above the feet each tick of a second's walk west along the ledge,
/// `north` of its edge.
fn walking_the_ledge(north: f64) -> Vec<f64> {
    let mut world = ledge();
    let creature = world
        .spawn_creature(at(5.0, north, 2.0), body(), senses())
        .expect("the ledge is free");
    let west = Direction::from_components(-1.0, 0.0, 0.0).expect("west is a direction");
    world
        .set_intent(creature, Intent::Move(west))
        .expect("the creature takes intents");
    (0..30)
        .map(|tick| {
            world.step();
            let motion = world.motion_of(creature).expect("the creature moves");
            assert!(motion.on_ground, "it walks along the ledge (tick {tick})");
            pelvis_height(&world, creature)
        })
        .collect()
}

#[test]
fn a_foot_over_a_drop_keeps_to_the_ledge() {
    let clear = walking_the_ledge(3.0);
    let edge = walking_the_ledge(0.05);
    for (tick, (edge, clear)) in edge.iter().zip(&clear).enumerate() {
        assert!(
            (edge - clear).abs() <= 0.01,
            "walking the edge, its pelvis stands {edge:.3} m above its feet, against {clear:.3} \
             m clear of it: a foot over the drop doesn't pull it down (tick {tick})"
        );
    }
}

// R22: over the dungeon's 0.5 m step, up and down (the owner's playtest: a foot cut through
// the step's edge, and the body sank into the step for a second after stepping up).

/// The floor, its ground `rise` higher from 1 m north on: a step up, or down if negative.
fn step(rise: f64) -> World {
    let mut terrain = Terrain::new(distance(0.25)).expect("test spacing is valid");
    for (from, to) in [
        (at(-10.0, -10.0, -1.0), at(10.0, 1.0, 0.0)),
        (at(-10.0, 1.0, -1.0), at(10.0, 10.0, rise)),
    ] {
        let bounds = WorldBounds::new(from, to).expect("test bounds are ordered");
        terrain.fill(bounds, soil()).expect("the fill has volume");
    }
    World::new(terrain, materials())
}

/// Where a part's joint is in the world, north and up.
fn joint_at(world: &World, creature: EntityId, role: Role) -> (f64, f64) {
    let body = world.body_of(creature).expect("the creature has a body");
    let pose = world.pose_of(creature).expect("the creature has a pose");
    let part = body.part(role).expect("a biped has the part");
    let placed = body.shape().place(pose).expect("the pose fits");
    let joint = placed.get(part).expect("placed").at;
    let feet = world
        .motion_of(creature)
        .expect("the creature moves")
        .position;
    (
        feet.y.metres() + joint.y_metres(),
        feet.z.metres() + joint.z_metres(),
    )
}

/// One tick of a walk: the capsule's feet's height, the pelvis's above them, each ankle.
struct Walked {
    feet: f64,
    pelvis: f64,
    ankles: [(f64, f64); 2],
}

/// Three seconds' walk north from 2 m south of the step, `rise` high.
fn walk_over(rise: f64) -> Vec<Walked> {
    let mut world = step(rise);
    let creature = world
        .spawn_creature(at(0.0, -2.0, 0.0), body(), senses())
        .expect("the floor is free");
    let north = Direction::from_components(0.0, 1.0, 0.0).expect("north is a direction");
    world
        .set_intent(creature, Intent::Move(north))
        .expect("the creature takes intents");
    (0..90)
        .map(|_| {
            world.step();
            let feet = world
                .motion_of(creature)
                .expect("the creature moves")
                .position
                .z
                .metres();
            Walked {
                feet,
                pelvis: pelvis_height(&world, creature),
                ankles: [Side::Left, Side::Right]
                    .map(|side| joint_at(&world, creature, Role::Foot(side))),
            }
        })
        .collect()
}

#[test]
fn a_foot_clears_the_step() {
    let (mut world, creature) = standing();
    run(&mut world, 1);
    let lifted = joint_at(&world, creature, Role::Foot(Side::Left)).1;
    for rise in [0.5, -0.5] {
        for (tick, walked) in walk_over(rise).iter().enumerate() {
            for (north, up) in walked.ankles {
                let under = if north >= 1.0 { rise } else { 0.0 };
                assert!(
                    up >= under + lifted - 0.02,
                    "an ankle at {up:.3} m stays above the ground under it, {under} m, with \
                     the ankle's height less 2 cm, a {rise} m step (tick {tick})"
                );
            }
        }
    }
}

#[test]
fn after_a_step_up_the_pelvis_is_soon_back() {
    let level = walk_over(0.0)[30..]
        .iter()
        .map(|walked| walked.pelvis)
        .fold(f64::MAX, f64::min);
    let walked = walk_over(0.5);
    let climbed = walked
        .iter()
        .position(|walked| walked.feet > 0.25)
        .expect("it climbed the step");
    for (tick, walked) in walked.iter().enumerate().skip(climbed + 9) {
        assert!(
            walked.pelvis >= level - 0.01,
            "0.3 s after climbing the step, the pelvis stands {:.3} m above the feet, against \
             {level:.3} m at its lowest walking on the level (tick {tick})",
            walked.pelvis
        );
    }
}

// R22: the pose reads the legs' own motion and the jump's rise (the mutants of #233: nothing
// checked that starting to walk leans, or that the tuck follows the rise).

#[test]
fn starting_to_walk_leans_forward() {
    let (mut world, creature) = standing();
    run(&mut world, 30);
    let still = chest_lean(&world, creature);
    let north = Direction::from_components(0.0, 1.0, 0.0).expect("north is a direction");
    world
        .set_intent(creature, Intent::Move(north))
        .expect("the creature takes intents");
    let most = (0..10)
        .map(|_| {
            world.step();
            chest_lean(&world, creature)
        })
        .fold(0.0, f64::max);
    assert!(
        most > still + 1.0,
        "speeding up leans the chest, {most:.2}° against {still:.2}° standing"
    );
}

/// How high the left ankle stands above the capsule's feet.
fn ankle_lift(world: &World, creature: EntityId) -> f64 {
    let feet = world
        .motion_of(creature)
        .expect("the creature moves")
        .position
        .z
        .metres();
    joint_at(world, creature, Role::Foot(Side::Left)).1 - feet
}

#[test]
fn a_rising_jump_tucks_by_its_rise() {
    let (mut world, creature) = standing();
    run(&mut world, 30);
    let rest = ankle_lift(&world, creature);
    let tuck = body().tuck().metres();
    world.begin_jump(creature).expect("the creature exists");
    run(&mut world, 8);
    world.jump(creature).expect("the creature exists");
    let mut lifts = Vec::new();
    for _ in 0..30 {
        world.step();
        if !world
            .motion_of(creature)
            .expect("the creature moves")
            .on_ground
        {
            lifts.push(ankle_lift(&world, creature) - rest);
        }
    }
    let (first, most) = (
        lifts.first().copied().expect("it left the ground"),
        lifts.iter().copied().fold(f64::MIN, f64::max),
    );
    assert!(
        first < 0.9 * tuck,
        "the tuck starts with the rise: {first:.3} m of {tuck:.3} m"
    );
    assert!(
        (most - tuck).abs() <= 0.02,
        "at its fullest the tuck lifts the feet by the body's tuck: {most:.3} m of {tuck:.3} m"
    );
}
