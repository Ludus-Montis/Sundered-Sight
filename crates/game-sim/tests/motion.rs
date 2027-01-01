//! Spec 0184, 4.1 R2–R6: the capsule's motion (`specs/0184-a-body.md`): at rest it stays put,
//! handling comes from mass and strength, it falls and lands, it is pushed, and facing turns
//! towards the move at a rate.
//!
//! Written before the implementation. Every terrain here has a soil floor with its top at 0 m,
//! spanning x and y from -10 m to 10 m, a grid spacing of 0.25 m. The body is the repository's
//! biped from content, 1.8 m tall and 80 kg, its size, strength, speeds and turn rate its body's
//! (spec 0184, 4.2; moved here from authored values, whose rules these tests keep). Values that
//! pass through a division or a square root are compared within `TOLERANCE`.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use anatomy::{Body, Slider};
use game_sim::materials::{
    Appearance, Fraction, Hardness, MaterialEntry, MaterialId, Materials, SrgbColour, Substance,
};
use game_sim::{
    intent::Intent,
    terrain::Terrain,
    world::{
        Acuity, EntityId, GRAVITY, Motion, Physique, SenseAbility, SpawnError, Trial, World,
        WorldError,
        tuning::{BACKWARD_SHARE, SIDEWAYS_SHARE},
    },
};
use quantities::{
    motion::{Impulse, Mass},
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};
use sense_kind::SenseKind;
use std::{collections::BTreeMap, num::NonZeroU16};

const TOLERANCE: f64 = 1e-9;
const TICK: f64 = 1.0 / 30.0;
const SPACING: f64 = 0.25;
const MASS: f64 = 80.0;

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

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let c = |m| WorldCoordinate::from_metres(m).expect("test value is a coordinate");
    WorldPosition::new(c(x), c(y), c(z))
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a distance")
}

fn direction(x: f64, y: f64, z: f64) -> Direction {
    Direction::from_components(x, y, z).expect("test value is a direction")
}

fn east() -> Direction {
    direction(1.0, 0.0, 0.0)
}

/// The repository's biped from content at `mass`, as strong at any mass: the muscle a heavier
/// one gains is offset by its quality, so handling compares mass alone (spec 0184, 4.1 R3).
fn body(mass: f64) -> Body {
    body_file::biped(
        distance(1.8),
        Mass::from_kilograms(mass).expect("test value is a mass"),
        &[(Slider::MuscleQuality, MASS / mass)],
    )
    .expect("the repository's biped builds")
}

fn senses() -> BTreeMap<SenseKind, SenseAbility> {
    let acuity = SenseAbility {
        acuity: Acuity::new(NonZeroU16::new(4).expect("4 is not zero")),
    };
    [(SenseKind::Touch, acuity)].into_iter().collect()
}

/// What the biped moves by, at the tests' mass (spec 0184, 4.2: from its body, never authored).
fn physique() -> Physique {
    Physique::of(&body(MASS), senses())
}

fn walk_speed() -> f64 {
    physique().walking_speed.metres_per_second()
}

fn run_speed() -> f64 {
    physique().running_speed.metres_per_second()
}

fn strength() -> f64 {
    physique().strength.newtons()
}

fn fill(terrain: &mut Terrain, min: (f64, f64, f64), max: (f64, f64, f64)) {
    let region = WorldBounds::new(at(min.0, min.1, min.2), at(max.0, max.1, max.2))
        .expect("test bounds are ordered");
    terrain
        .fill(region, soil())
        .expect("test fills have volume");
}

/// The floor every test stands on, its top at 0 m, `depth` thick.
fn floor(depth: f64) -> Terrain {
    let mut terrain = Terrain::new(distance(SPACING)).expect("test spacing is valid");
    fill(&mut terrain, (-10.0, -10.0, -depth), (10.0, 10.0, 0.0));
    terrain
}

fn spawned(terrain: Terrain, at_: WorldPosition, mass: f64) -> (World, EntityId) {
    let mut world = World::new(terrain, materials());
    let creature = world
        .spawn_creature(at_, body(mass), senses())
        .expect("the test spawns in free space");
    (world, creature)
}

fn standing(terrain: Terrain) -> (World, EntityId) {
    spawned(terrain, at(0.0, 0.0, 0.0), MASS)
}

fn run(world: &mut World, ticks: u32) {
    for _ in 0..ticks {
        world.step();
    }
}

fn intend(world: &mut World, creature: EntityId, intent: Intent) {
    world
        .set_intent(creature, intent)
        .expect("the creature exists");
}

fn motion(world: &World, creature: EntityId) -> Motion {
    world.motion_of(creature).expect("the creature exists")
}

fn speed(world: &World, creature: EntityId) -> f64 {
    motion(world, creature).velocity.speed().metres_per_second()
}

fn push(world: &mut World, creature: EntityId, x: f64, y: f64, z: f64) {
    let impulse = Impulse::from_newton_seconds(x, y, z).expect("test value is an impulse");
    world.push(creature, impulse).expect("the creature exists");
}

fn near(actual: f64, expected: f64, within: f64) -> bool {
    (actual - expected).abs() <= within
}

// R2: At rest a body stays put.

#[test]
fn a_body_at_rest_stays_put() {
    let (mut world, creature) = spawned(floor(1.0), at(0.0, 0.0, 1.0), MASS);
    run(&mut world, 90);
    let landed = motion(&world, creature);

    run(&mut world, 300);

    assert!(landed.on_ground, "it lands");
    assert_eq!(
        motion(&world, creature),
        landed,
        "it neither moves nor turns"
    );
    assert!(near(
        landed.velocity.speed().metres_per_second(),
        0.0,
        TOLERANCE
    ));
    assert!(near(landed.position.z.metres(), 0.0, TOLERANCE));
}

#[test]
fn spawning_inside_solid_is_refused() {
    let mut terrain = floor(1.0);
    fill(&mut terrain, (2.0, -1.0, 0.0), (3.0, 1.0, 2.0));
    let mut world = World::new(terrain, materials());

    let in_the_floor = world.spawn_creature(at(0.0, 0.0, -0.5), body(MASS), senses());
    let in_a_wall = world.spawn_creature(at(2.5, 0.0, 0.0), body(MASS), senses());

    assert_eq!(in_the_floor, Err(SpawnError::NoRoom));
    assert_eq!(in_a_wall, Err(SpawnError::NoRoom));
}

#[test]
fn a_body_spawned_on_the_floor_stands_at_once() {
    let (world, creature) = standing(floor(1.0));

    assert!(motion(&world, creature).on_ground);
}

// R3: Handling comes from mass and strength.

#[test]
fn walking_speeds_up_by_its_strength_over_its_mass() {
    let (mut world, creature) = standing(floor(1.0));
    intend(&mut world, creature, Intent::Move(east()));
    let each_tick = strength() / MASS * TICK;

    run(&mut world, 1);
    let after_one = speed(&world, creature);
    run(&mut world, 6);
    let after_seven = speed(&world, creature);
    run(&mut world, 1);

    assert!(near(after_one, each_tick, TOLERANCE), "{after_one} m/s");
    assert!(after_seven < walk_speed(), "not yet at speed after 7 ticks");
    assert!(
        near(speed(&world, creature), walk_speed(), TOLERANCE),
        "at speed after 8"
    );
}

#[test]
fn stopping_slows_by_the_same_push() {
    let (mut world, creature) = standing(floor(1.0));
    intend(&mut world, creature, Intent::Move(east()));
    run(&mut world, 30);
    intend(&mut world, creature, Intent::Stop);

    run(&mut world, 1);
    let after_one = speed(&world, creature);
    run(&mut world, 7);

    assert!(near(
        after_one,
        walk_speed() - strength() / MASS * TICK,
        TOLERANCE
    ));
    assert!(near(speed(&world, creature), 0.0, TOLERANCE));
}

#[test]
fn a_heavier_body_is_slower_to_start() {
    let (mut world, creature) = spawned(floor(1.0), at(0.0, 0.0, 0.0), 2.0 * MASS);
    intend(&mut world, creature, Intent::Move(east()));

    run(&mut world, 1);

    assert!(near(
        speed(&world, creature),
        strength() / (2.0 * MASS) * TICK,
        TOLERANCE
    ));
}

#[test]
fn stepping_down_beside_a_lip_brushes_clear_of_it() {
    // A floor at 0 m west of x 0; east of it an upper step at -0.25 m north of y 1 m and a
    // lower one at -0.75 m south of it. Standing on the upper step, the body's rim reaches over
    // the floor's lip, a step there; a step down, the same lip is a wall beside it (found in
    // play, 2027-01-01: the trench's stairs, at (13.65, 6.00, -0.25) walking 226°).
    let mut terrain = Terrain::new(distance(SPACING)).expect("test spacing is valid");
    fill(&mut terrain, (-5.0, -5.0, -1.0), (0.0, 5.0, 0.0));
    fill(&mut terrain, (0.0, 1.0, -1.0), (5.0, 5.0, -0.25));
    fill(&mut terrain, (0.0, -5.0, -1.0), (5.0, 1.0, -0.75));
    let (mut world, creature) = spawned(terrain, at(0.4, 1.2, -0.25), MASS);
    let south_west = direction(-1.0, -1.0, 0.0);
    world
        .look(creature, south_west)
        .expect("the creature exists");
    intend(&mut world, creature, Intent::Move(south_west));

    run(&mut world, 60);
    let walked = motion(&world, creature).position;

    assert!(
        near(walked.z.metres(), -0.75, TOLERANCE),
        "down on the lower step: {walked:?}"
    );
    assert!(walked.y.metres() < 0.5, "and on south: {walked:?}");
    assert!(short_of(0.0, -walked.x.metres()) || walked.x.metres() >= 0.25 - TOLERANCE);
}

// R4: Falls.

#[test]
fn walking_off_a_ledge_falls_and_lands() {
    let mut terrain = Terrain::new(distance(SPACING)).expect("test spacing is valid");
    fill(&mut terrain, (-10.0, -10.0, -1.0), (2.0, 10.0, 0.0));
    fill(&mut terrain, (2.0, -10.0, -3.0), (10.0, 10.0, -2.0));
    let (mut world, creature) = standing(terrain);
    intend(&mut world, creature, Intent::Move(east()));

    run(&mut world, 90);
    let landed = motion(&world, creature);

    assert!(landed.position.x.metres() > 2.0, "it walked off");
    assert!(
        near(landed.position.z.metres(), -2.0, TOLERANCE),
        "on the floor below"
    );
    assert!(landed.on_ground);
}

#[test]
fn a_fall_speeds_up_by_gravity() {
    let (mut world, creature) = spawned(floor(1.0), at(0.0, 0.0, 5.0), MASS);

    run(&mut world, 15);
    let fallen = 5.0 - motion(&world, creature).position.z.metres();

    let expected = 0.5 * GRAVITY * 0.5 * 0.5;
    assert!(
        near(fallen, expected, 0.01),
        "fell {fallen} m, expected {expected} m"
    );
    assert!(!motion(&world, creature).on_ground);
}

#[test]
fn a_long_fall_never_passes_through_a_thin_floor() {
    let (mut world, creature) = spawned(floor(SPACING), at(0.0, 0.0, 10.0), MASS);

    run(&mut world, 120);

    let landed = motion(&world, creature);
    assert!(
        near(landed.position.z.metres(), 0.0, TOLERANCE),
        "on the floor"
    );
    assert!(landed.on_ground);
}

#[test]
fn a_landed_body_feels_the_ground_underfoot() {
    let (mut world, creature) = spawned(floor(1.0), at(0.0, 0.0, 2.0), MASS);

    run(&mut world, 60);

    let contacts = world.contacts_of(creature).expect("the creature exists");
    assert!(contacts.underfoot.is_some(), "the floor is underfoot");
}

// R4a: In the air the whole body collides (found in play, 2027-01-01: falling through a step,
// stuck in the trench's side, stuck on a wall mid-jump).

/// Whether a body standing at `x` with the character's radius is clear of a face at `face`,
/// approached from below x.
fn short_of(face: f64, x: f64) -> bool {
    x <= face - physique().capsule.radius.metres() + TOLERANCE
}

#[test]
fn a_body_in_the_air_is_stopped_by_a_step_it_meets_below_its_top() {
    let mut terrain = floor(1.0);
    fill(&mut terrain, (2.0, -3.0, 0.0), (4.0, 3.0, 0.5));
    let (mut world, creature) = spawned(terrain, at(1.6, 0.0, 0.3), MASS);

    push(&mut world, creature, 300.0, 0.0, 0.0);
    let mut lowest_over_the_step = f64::INFINITY;
    for _ in 0..30 {
        world.step();
        let position = motion(&world, creature).position;
        if position.x.metres() > 2.0 - 0.25 + TOLERANCE {
            lowest_over_the_step = lowest_over_the_step.min(position.z.metres());
        }
    }
    let landed = motion(&world, creature);

    assert!(
        lowest_over_the_step >= 0.5 - TOLERANCE,
        "never inside the step: as low as {lowest_over_the_step} m past its face"
    );
    assert!(
        short_of(2.0, landed.position.x.metres()),
        "stopped at its side: {:?}",
        landed.position
    );
    assert!(near(landed.position.z.metres(), 0.0, TOLERANCE) && landed.on_ground);
}

#[test]
fn a_body_falling_into_a_trench_lands_clear_of_its_sides_and_walks_along_it() {
    let mut terrain = Terrain::new(distance(SPACING)).expect("test spacing is valid");
    fill(&mut terrain, (-10.0, -10.0, -2.0), (0.0, 10.0, 0.0));
    fill(&mut terrain, (0.0, -10.0, -2.0), (0.75, 10.0, -1.25));
    fill(&mut terrain, (0.75, -10.0, -2.0), (10.0, 10.0, 0.0));
    let (mut world, creature) = spawned(terrain, at(-1.0, 0.0, 0.0), MASS);
    intend(&mut world, creature, Intent::Move(east()));
    // Walks off, then stops meaning to move, so it doesn't mantle out (point 11).
    while motion(&world, creature).on_ground {
        world.step();
    }
    intend(&mut world, creature, Intent::Stop);

    run(&mut world, 60);
    let landed = motion(&world, creature);
    intend(&mut world, creature, Intent::Move(direction(0.0, 1.0, 0.0)));
    run(&mut world, 30);
    let walked = motion(&world, creature);

    assert!(near(landed.position.z.metres(), -1.25, TOLERANCE) && landed.on_ground);
    assert!(
        short_of(0.75, landed.position.x.metres()),
        "clear of the far side: {:?}",
        landed.position
    );
    assert!(
        walked.position.y.metres() - landed.position.y.metres() > 0.5,
        "it walks along the trench: from {:?} to {:?}",
        landed.position,
        walked.position
    );
}

#[test]
fn a_body_steering_into_a_wall_in_the_air_slides_along_it() {
    let mut terrain = floor(1.0);
    fill(&mut terrain, (2.0, -5.0, 0.0), (3.0, 5.0, 5.0));
    let (mut world, creature) = spawned(terrain, at(1.7, 0.0, 3.0), MASS);
    world
        .set_trial(
            creature,
            Trial {
                air_steering: 0.3,
                ..Trial::default()
            },
        )
        .expect("the creature exists");
    intend(&mut world, creature, Intent::Move(direction(1.0, 1.0, 0.0)));

    push(&mut world, creature, 120.0, 120.0, 0.0);
    run(&mut world, 15);
    let slid = motion(&world, creature);

    assert!(!slid.on_ground, "still in the air");
    assert!(short_of(2.0, slid.position.x.metres()), "outside the wall");
    assert!(
        slid.position.y.metres() > 0.3,
        "slid along it: {:?}",
        slid.position
    );
}

#[test]
fn a_body_in_the_air_stays_clear_of_both_walls_of_a_corner() {
    // A tall wall east from x 1 m, a step north from y 1 m with its top at 0.5 m: a body
    // falling beside both, pushed into the corner between them (found in play, 2027-01-01:
    // the trench's east side and its lower step).
    let corner = || {
        let mut terrain = floor(1.0);
        fill(&mut terrain, (1.0, -5.0, 0.0), (3.0, 5.0, 3.0));
        fill(&mut terrain, (-5.0, 1.0, 0.0), (1.0, 3.0, 0.5));
        terrain
    };
    for (x, y) in [
        (120.0, 40.0),
        (120.0, 80.0),
        (80.0, 120.0),
        (40.0, 120.0),
        (100.0, 100.0),
    ] {
        let (mut world, creature) = spawned(corner(), at(0.5, 0.5, 0.3), MASS);
        push(&mut world, creature, x, y, 0.0);

        for tick in 0..30 {
            world.step();
            let at_ = motion(&world, creature).position;
            assert!(
                short_of(1.0, at_.x.metres()) && short_of(1.0, at_.y.metres()),
                "pushed ({x}, {y}), tick {tick}: into a wall at {at_:?}"
            );
        }
    }
}

#[test]
fn a_body_falling_past_a_lip_beside_a_wall_stays_clear_of_the_wall() {
    // A floor at 0 m west of x 1 m and at -0.25 m east of it, a tall wall north from y 1 m: a
    // body flying north-east drops past the lip beside the wall (found in play, 2027-01-01:
    // the top of the trench's stairs).
    let mut terrain = Terrain::new(distance(SPACING)).expect("test spacing is valid");
    fill(&mut terrain, (-5.0, -5.0, -1.0), (1.0, 5.0, 0.0));
    fill(&mut terrain, (1.0, -5.0, -1.0), (5.0, 5.0, -0.25));
    fill(&mut terrain, (-5.0, 1.0, -1.0), (5.0, 3.0, 3.0));
    let (mut world, creature) = spawned(terrain, at(0.8, 0.5, 0.6), MASS);
    push(&mut world, creature, 84.0, 84.0, 0.0);

    for tick in 0..30 {
        world.step();
        let at_ = motion(&world, creature).position;
        assert!(
            short_of(1.0, at_.y.metres()),
            "tick {tick}: into the wall at {at_:?}"
        );
    }
}

#[test]
fn a_body_dropping_off_an_edge_is_pushed_clear_of_it() {
    // Spawned with its centre just past an edge, its rim still over the floor it overhangs: it
    // slides off the edge as it drops, rather than sinking into the edge's side.
    let mut terrain = Terrain::new(distance(SPACING)).expect("test spacing is valid");
    fill(&mut terrain, (-5.0, -5.0, -2.0), (0.0, 5.0, 0.0));
    fill(&mut terrain, (0.0, -5.0, -2.0), (5.0, 5.0, -1.25));
    let (mut world, creature) = spawned(terrain, at(0.1, 0.0, 0.0), MASS);

    run(&mut world, 30);
    let landed = motion(&world, creature);
    intend(&mut world, creature, Intent::Move(direction(0.0, 1.0, 0.0)));
    run(&mut world, 30);
    let walked = motion(&world, creature);

    assert!(near(landed.position.z.metres(), -1.25, TOLERANCE) && landed.on_ground);
    assert!(
        landed.position.x.metres() >= 0.25 - TOLERANCE,
        "clear of the edge's side: {:?}",
        landed.position
    );
    assert!(
        walked.position.y.metres() > 0.5,
        "and free to walk: {:?}",
        walked.position
    );
}

// R5: Pushes.

#[test]
fn a_push_moves_a_body_and_its_legs_stop_it() {
    let (mut world, creature) = standing(floor(1.0));

    push(&mut world, creature, 40.0, 0.0, 0.0);
    let pushed = motion(&world, creature).velocity;
    run(&mut world, 5);

    assert!(near(pushed.x(), 0.5, TOLERANCE), "40 N·s over 80 kg");
    assert!(
        near(speed(&world, creature), 0.0, TOLERANCE),
        "its legs stop it"
    );
    assert!(
        motion(&world, creature).position.x.metres() > 0.0,
        "it moved"
    );
}

#[test]
fn a_heavier_body_is_pushed_less() {
    let (mut world, creature) = spawned(floor(1.0), at(0.0, 0.0, 0.0), 2.0 * MASS);

    push(&mut world, creature, 40.0, 0.0, 0.0);

    assert!(near(motion(&world, creature).velocity.x(), 0.25, TOLERANCE));
}

#[test]
fn a_body_pushed_into_a_wall_stops_still() {
    let mut terrain = floor(1.0);
    fill(&mut terrain, (2.0, -3.0, -1.0), (3.0, 3.0, 2.0));
    let (mut world, creature) = spawned(terrain, at(1.7, 0.0, 0.0), MASS);

    push(&mut world, creature, 120.0, 0.0, 0.0);
    run(&mut world, 20);
    let settled = motion(&world, creature).position;
    run(&mut world, 10);

    assert_eq!(
        motion(&world, creature).position,
        settled,
        "it doesn't tremble"
    );
    assert!(
        settled.x.metres() <= 2.0 - 0.25 + TOLERANCE,
        "outside the wall"
    );
}

#[test]
fn a_push_in_the_air_carries_on() {
    let (mut world, creature) = spawned(floor(1.0), at(0.0, 0.0, 5.0), MASS);

    push(&mut world, creature, 80.0, 0.0, 0.0);
    run(&mut world, 15);

    assert!(near(
        motion(&world, creature).position.x.metres(),
        0.5,
        1e-6
    ));
}

#[test]
fn pushing_an_unknown_creature_is_refused() {
    let (mut world, creature) = standing(floor(1.0));
    let mut other = World::new(floor(1.0), materials());
    let impulse = Impulse::from_newton_seconds(1.0, 0.0, 0.0).expect("test value is an impulse");

    assert_eq!(
        other.push(creature, impulse),
        Err(WorldError::UnknownEntity)
    );
    assert_eq!(world.push(creature, impulse), Ok(()));
}

// R5a: A reset (spec 0184, 4.1 point 12; THROWAWAY with the development commands).

#[test]
fn a_reset_puts_a_body_at_rest_where_asked() {
    let (mut world, creature) = standing(floor(1.0));
    intend(&mut world, creature, Intent::Move(east()));
    run(&mut world, 30);
    push(&mut world, creature, 0.0, 0.0, 200.0);
    world.step();

    world
        .reset_creature(creature, at(-2.0, 1.0, 0.0))
        .expect("there is room there");
    let reset = motion(&world, creature);

    assert_eq!(reset.position, at(-2.0, 1.0, 0.0));
    assert!(
        near(reset.velocity.speed().metres_per_second(), 0.0, TOLERANCE),
        "at rest"
    );
    assert!(reset.on_ground && !reset.mantling);
    assert!(near(reset.facing.y(), 1.0, TOLERANCE), "facing north");
    run(&mut world, 30);
    assert_eq!(
        motion(&world, creature).position,
        at(-2.0, 1.0, 0.0),
        "and it stays, meaning no move"
    );
}

#[test]
fn a_reset_into_solid_or_of_no_one_is_refused() {
    let (mut world, creature) = standing(floor(1.0));

    assert_eq!(
        world.reset_creature(creature, at(0.0, 0.0, -0.5)),
        Err(WorldError::NoRoom)
    );
    let mut other = World::new(floor(1.0), materials());
    assert_eq!(
        other.reset_creature(creature, at(0.0, 0.0, 0.0)),
        Err(WorldError::UnknownEntity)
    );
    assert_eq!(
        motion(&world, creature).position,
        at(0.0, 0.0, 0.0),
        "unmoved"
    );
}

// R6: Facing.

fn facing(world: &World, creature: EntityId) -> (f64, f64) {
    let f = motion(world, creature).facing;
    (f.x(), f.y())
}

#[test]
fn facing_turns_towards_the_move_at_its_rate() {
    let (mut world, creature) = standing(floor(1.0));
    let start = facing(&world, creature);
    intend(
        &mut world,
        creature,
        Intent::Move(direction(0.0, -1.0, 0.0)),
    );

    run(&mut world, 7);
    let partway = facing(&world, creature);
    run(&mut world, 8);

    assert!(near(start.1, 1.0, TOLERANCE), "it starts facing north");
    assert!(
        partway.1 > -1.0 + 1e-6,
        "not yet turned round after 7 ticks"
    );
    let (x, y) = facing(&world, creature);
    assert!(
        near(x, 0.0, 1e-9) && near(y, -1.0, 1e-9),
        "turned in half a second"
    );
}

#[test]
fn facing_stays_when_stopped_or_pushed() {
    let (mut world, creature) = standing(floor(1.0));
    intend(&mut world, creature, Intent::Move(east()));
    run(&mut world, 30);
    let turned = facing(&world, creature);
    intend(&mut world, creature, Intent::Stop);

    push(&mut world, creature, 0.0, 60.0, 0.0);
    run(&mut world, 30);

    assert!(near(turned.0, 1.0, 1e-9), "it faced east");
    assert_eq!(facing(&world, creature), turned);
}

// R6a: A body told where to look faces that way, and moves any way (point 9, owner
// 2027-01-01): slower sideways and backwards.

fn look(world: &mut World, creature: EntityId, x: f64, y: f64) {
    world
        .look(creature, direction(x, y, 0.0))
        .expect("the creature exists");
}

#[test]
fn a_body_told_where_to_look_turns_that_way_not_to_its_move() {
    let (mut world, creature) = standing(floor(1.0));
    look(&mut world, creature, 1.0, 0.0);
    intend(
        &mut world,
        creature,
        Intent::Move(direction(0.0, -1.0, 0.0)),
    );

    run(&mut world, 3);
    let partway = facing(&world, creature);
    run(&mut world, 12);

    assert!(
        partway.0 < 1.0 - 1e-6,
        "not yet turned after 3 ticks: {partway:?}"
    );
    let (x, y) = facing(&world, creature);
    assert!(
        near(x, 1.0, 1e-9) && near(y, 0.0, 1e-9),
        "facing east, its look: ({x}, {y})"
    );
}

/// The speed a body looking north settles to, walking along `x`, `y`.
fn settled_speed_looking_north(x: f64, y: f64) -> f64 {
    let (mut world, creature) = standing(floor(1.0));
    look(&mut world, creature, 0.0, 1.0);
    intend(&mut world, creature, Intent::Move(direction(x, y, 0.0)));
    run(&mut world, 30);
    speed(&world, creature)
}

#[test]
fn a_body_walks_slower_sideways_and_backwards_than_ahead() {
    let ahead = settled_speed_looking_north(0.0, 1.0);
    let sideways = settled_speed_looking_north(1.0, 0.0);
    let back = settled_speed_looking_north(0.0, -1.0);

    assert!(
        near(ahead, walk_speed(), 1e-9),
        "ahead at walking speed: {ahead}"
    );
    assert!(
        near(sideways, walk_speed() * SIDEWAYS_SHARE, 1e-9),
        "sideways: {sideways}"
    );
    assert!(
        near(back, walk_speed() * BACKWARD_SHARE, 1e-9),
        "backwards: {back}"
    );
}

#[test]
fn a_body_never_told_where_to_look_walks_at_full_speed_any_way() {
    let (mut world, creature) = standing(floor(1.0));
    intend(
        &mut world,
        creature,
        Intent::Move(direction(0.0, -1.0, 0.0)),
    );

    run(&mut world, 30);

    assert!(
        near(speed(&world, creature), walk_speed(), 1e-9),
        "facing its move, as before"
    );
}

#[test]
fn looking_for_an_unknown_creature_is_refused() {
    let (_, creature) = standing(floor(1.0));
    let mut other = World::new(floor(1.0), materials());

    assert_eq!(
        other.look(creature, direction(1.0, 0.0, 0.0)),
        Err(WorldError::UnknownEntity)
    );
}

// R6b: Running (point 14, owner 2027-01-01).

fn run_at(world: &mut World, creature: EntityId, running: bool) {
    world.run(creature, running).expect("the creature exists");
}

#[test]
fn running_reaches_its_running_speed_by_the_same_strength() {
    let (mut world, creature) = standing(floor(1.0));
    run_at(&mut world, creature, true);
    intend(&mut world, creature, Intent::Move(east()));

    run(&mut world, 5);
    let early = speed(&world, creature);
    run(&mut world, 40);

    assert!(
        near(early, strength() / MASS * 5.0 * TICK, 1e-9),
        "speeding up by strength over mass: {early}"
    );
    assert!(
        near(speed(&world, creature), run_speed(), 1e-9),
        "at its running speed"
    );
}

#[test]
fn running_sideways_is_slower_by_the_walks_share() {
    let (mut world, creature) = standing(floor(1.0));
    look(&mut world, creature, 0.0, 1.0);
    run_at(&mut world, creature, true);
    intend(&mut world, creature, Intent::Move(east()));

    run(&mut world, 60);

    assert!(near(
        speed(&world, creature),
        run_speed() * SIDEWAYS_SHARE,
        1e-9
    ));
}

#[test]
fn letting_go_of_the_run_walks_again() {
    let (mut world, creature) = standing(floor(1.0));
    run_at(&mut world, creature, true);
    intend(&mut world, creature, Intent::Move(east()));
    run(&mut world, 45);
    run_at(&mut world, creature, false);

    run(&mut world, 45);

    assert!(near(speed(&world, creature), walk_speed(), 1e-9));
}

#[test]
fn running_for_an_unknown_creature_is_refused() {
    let (_, creature) = standing(floor(1.0));
    let mut other = World::new(floor(1.0), materials());

    assert_eq!(other.run(creature, true), Err(WorldError::UnknownEntity));
}

// Answers to #192's mutants: a push lifts a body off the ground only upwards, and a body is
// spawned only where its side is clear as well as its column.

#[test]
fn only_an_upward_push_lifts_a_body_off_the_ground() {
    for (z, lifted) in [(120.0, true), (0.0, false), (-120.0, false)] {
        let (mut world, creature) = standing(floor(1.0));

        push(&mut world, creature, 40.0, 0.0, z);

        assert_eq!(
            motion(&world, creature).on_ground,
            !lifted,
            "a push of {z} N·s up"
        );
    }
}

#[test]
fn spawning_with_a_side_in_a_wall_is_refused() {
    let mut terrain = floor(1.0);
    fill(&mut terrain, (2.0, -3.0, 0.0), (3.0, 3.0, 3.0));
    let mut world = World::new(terrain, materials());

    let spawned = world.spawn_creature(at(1.85, 0.0, 0.0), body(MASS), senses());

    assert_eq!(
        spawned,
        Err(SpawnError::NoRoom),
        "its column is clear, its side isn't"
    );
}
