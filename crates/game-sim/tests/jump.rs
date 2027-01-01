//! Spec 0184, 4.1 R7 and R9: the jump (`specs/0184-a-body.md`): its push set by how long it is
//! held, committed in the air, needing the ground or a moment after leaving it; and the
//! trial's other styles, steering in the air and unweighted walking (THROWAWAY until the owner
//! chooses, point 3).
//!
//! Written before the implementation. A soil floor with its top at 0 m spans x and y from -10 m
//! to 10 m, on a 0.25 m grid. The body is the repository's biped from content, 1.8 m tall and
//! 80 kg, stepping its knee height, its strength, speeds, tuck and reach its body's (spec 0184,
//! 4.2). Its full push is its strength for half a second; its legs tuck in the air besides
//! (point 10).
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
    world::{
        Acuity, EntityId, GRAVITY, JumpStyle, Motion, Physique, SenseAbility, Trial,
        World,
        tuning::{
            CLEARANCE_MARGIN, CUT, FULL_HOLD, HOP, MANTLE_TIME, PUSH_TIME,
        },
    },
};
use quantities::{
    motion::Mass,
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};
use sense_kind::SenseKind;
use anatomy::{Body, Slider};
use std::{collections::BTreeMap, num::NonZeroU16};

const MASS: f64 = 80.0;
/// Where the trench begins along x, and how wide it is (spec 0184, 4.1 point 5).
const EDGE: f64 = 2.0;
const TRENCH: f64 = 1.0;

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

fn east() -> Direction {
    Direction::from_components(1.0, 0.0, 0.0).expect("test value is a direction")
}

/// The repository's biped from content at `mass`, as strong at any mass: the muscle a heavier
/// one gains is offset by its quality, so a heavier body jumps lower (spec 0184, 4.1 R7).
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

/// What the biped at `mass` moves and jumps by (spec 0184, 4.2: from its body).
fn physique(mass: f64) -> Physique {
    Physique::of(&body(mass), senses())
}

fn strength() -> f64 {
    physique(MASS).strength.newtons()
}

fn walk_speed() -> f64 {
    physique(MASS).walking_speed.metres_per_second()
}

fn fill(terrain: &mut Terrain, min: (f64, f64, f64), max: (f64, f64, f64)) {
    let region = WorldBounds::new(at(min.0, min.1, min.2), at(max.0, max.1, max.2))
        .expect("test bounds are ordered");
    terrain
        .fill(region, soil())
        .expect("test fills have volume");
}

fn floor() -> Terrain {
    let mut terrain = Terrain::new(distance(0.25)).expect("test spacing is valid");
    fill(&mut terrain, (-10.0, -10.0, -1.0), (10.0, 10.0, 0.0));
    terrain
}

/// The floor with a trench across it from `EDGE`, `TRENCH` wide and 1.25 m deep.
fn trench() -> Terrain {
    let mut terrain = Terrain::new(distance(0.25)).expect("test spacing is valid");
    fill(&mut terrain, (-10.0, -10.0, -2.0), (EDGE, 10.0, 0.0));
    fill(
        &mut terrain,
        (EDGE, -10.0, -2.0),
        (EDGE + TRENCH, 10.0, -1.25),
    );
    fill(
        &mut terrain,
        (EDGE + TRENCH, -10.0, -2.0),
        (10.0, 10.0, 0.0),
    );
    terrain
}

fn world_on(terrain: Terrain, at_: WorldPosition, mass: f64) -> (World, EntityId) {
    let mut world = World::new(terrain, materials());
    let creature = world
        .spawn_creature(at_, body(mass), senses())
        .expect("the test spawns in free space");
    (world, creature)
}

fn standing() -> (World, EntityId) {
    world_on(floor(), at(0.0, 0.0, 0.0), MASS)
}

fn motion(world: &World, creature: EntityId) -> Motion {
    world.motion_of(creature).expect("the creature exists")
}

fn height(world: &World, creature: EntityId) -> f64 {
    world
        .motion_of(creature)
        .expect("the creature exists")
        .position
        .z
        .metres()
}

/// Holds a jump for `ticks`, releases it, and returns the highest the feet rose.
fn jump_held(world: &mut World, creature: EntityId, ticks: u32) -> f64 {
    world.begin_jump(creature).expect("the creature exists");
    for _ in 0..ticks {
        world.step();
    }
    world.jump(creature).expect("the creature exists");
    peak(world, creature)
}

/// Steps two seconds and returns the highest the feet rose meanwhile.
fn peak(world: &mut World, creature: EntityId) -> f64 {
    let mut highest = height(world, creature);
    for _ in 0..60 {
        world.step();
        highest = highest.max(height(world, creature));
    }
    highest
}

/// How high a full push lifts the body's centre.
fn full_rise(mass: f64) -> f64 {
    let push = strength() * PUSH_TIME.seconds();
    push * push / (2.0 * GRAVITY * mass * mass)
}

/// How far a full jump's legs tuck: a share of the legs, a share of the height.
fn full_tuck() -> f64 {
    physique(MASS).tuck.metres()
}

/// How high a full jump lifts the feet: the centre's rise and the tuck (point 10).
fn full_height(mass: f64) -> f64 {
    full_rise(mass) + full_tuck()
}

// R7a: The step height and the tuck (point 10, owner 2027-01-01).

#[test]
fn the_step_height_is_the_knee_height() {
    let step = physique(MASS).capsule.step_height;

    assert_eq!(step, body(MASS).step_height(), "steps its knee height");
}

#[test]
fn the_clearance_is_the_full_rise_and_the_tuck() {
    let clearance = |mass| physique(mass).jump_clearance().metres();

    assert!((clearance(MASS) - full_height(MASS)).abs() <= 1e-9);
    assert!(
        clearance(MASS) >= CLEARANCE_MARGIN * physique(MASS).capsule.step_height.metres(),
        "the character clears its step with the margin"
    );
    assert!(clearance(2.0 * MASS) < clearance(MASS), "heavier, lower");
}

/// The top of a ledge the margin above the body's step height, rounded down to the 0.125 m
/// grid it is filled on: too high to step onto, low enough that a full jump must clear it.
const LEDGE: f64 = 0.625;

/// Jumps at the ledge, starting 0.75 m short of its face, walking at it while holding for
/// `hold` ticks, then stopping as it releases; returns where the body is two seconds after. A
/// full jump's feet are above the ledge from about 0.2 s to 0.5 s after the release, so it
/// must leave the ground 0.3 m to 0.75 m short of the face: here about 0.5 m.
fn jump_at_a_ledge(hold: u32) -> WorldPosition {
    let mut terrain = Terrain::new(distance(0.125)).expect("test spacing is valid");
    fill(&mut terrain, (-10.0, -10.0, -1.0), (10.0, 10.0, 0.0));
    fill(&mut terrain, (0.75, -3.0, 0.0), (3.0, 3.0, LEDGE));
    let (mut world, creature) = world_on(terrain, at(-0.25, 0.0, 0.0), MASS);
    world
        .set_intent(creature, Intent::Move(east()))
        .expect("the creature exists");
    world.begin_jump(creature).expect("the creature exists");
    for _ in 0..hold {
        world.step();
    }
    world.jump(creature).expect("the creature exists");
    world
        .set_intent(creature, Intent::Stop)
        .expect("the creature exists");
    for _ in 0..60 {
        world.step();
    }
    world.position_of(creature).expect("the creature exists")
}

#[test]
fn a_full_jump_lands_on_a_ledge_above_its_step_height() {
    let step = physique(MASS).capsule.step_height.metres();
    assert!(
        LEDGE > step && LEDGE <= CLEARANCE_MARGIN * step,
        "the ledge is the test's"
    );

    let landed = jump_at_a_ledge(FULL_HOLD);

    assert!(
        (landed.z.metres() - LEDGE).abs() <= 1e-9 && landed.x.metres() > 0.75,
        "on top of the ledge: {landed:?}"
    );
}

#[test]
fn a_hop_does_not_reach_a_ledge_above_its_step_height() {
    let landed = jump_at_a_ledge(0);

    assert!(landed.z.metres().abs() <= 1e-9, "at its foot: {landed:?}");
}

// R7: The jump.

#[test]
fn a_full_jump_lifts_the_feet_by_its_rise_and_its_tuck() {
    let (mut world, creature) = standing();

    let rose = jump_held(&mut world, creature, FULL_HOLD);

    assert!((rose - full_height(MASS)).abs() <= 0.01, "rose {rose} m");
    assert!(height(&world, creature).abs() <= 1e-9, "and landed");
}

#[test]
fn a_longer_hold_jumps_higher_up_to_the_full_push() {
    let rise = |ticks| {
        let (mut world, creature) = standing();
        jump_held(&mut world, creature, ticks)
    };

    let (tap, half, full, longer) = (rise(0), rise(4), rise(FULL_HOLD), rise(20));

    assert!(tap > 0.0, "a tap hops");
    assert!(tap < half && half < full, "{tap} < {half} < {full}");
    assert!(
        (longer - full).abs() <= 1e-9,
        "no higher than the full push"
    );
}

#[test]
fn a_heavier_body_jumps_lower() {
    let (mut world, creature) = world_on(floor(), at(0.0, 0.0, 0.0), 2.0 * MASS);

    let rose = jump_held(&mut world, creature, FULL_HOLD);

    assert!(
        (rose - full_height(2.0 * MASS)).abs() <= 0.01,
        "rose {rose} m"
    );
}

/// Walks east from well short of the trench, holding the jump for `hold` ticks so that it is
/// released at the edge, and returns where the body ends up two seconds later, having stopped
/// meaning to move as it let go.
fn run_up_and_jump(hold: u32) -> WorldPosition {
    run_up_and_jump_then(hold, Intent::Stop).0
}

/// As `run_up_and_jump`, meaning `then` once it lets go; and whether it mantled meanwhile.
fn run_up_and_jump_then(hold: u32, then: Intent) -> (WorldPosition, bool) {
    let (mut world, creature) = world_on(trench(), at(0.0, 0.0, 0.0), MASS);
    world
        .set_intent(creature, Intent::Move(east()))
        .expect("the creature exists");
    let travel = walk_speed() / 30.0;
    let begin_at = EDGE - travel * f64::from(hold) - 0.02;
    let mut begun = false;
    for _ in 0..200 {
        let x = world.position_of(creature).expect("exists").x.metres();
        if !begun && x >= begin_at {
            world.begin_jump(creature).expect("the creature exists");
            begun = true;
        }
        if begun && x >= EDGE - 0.02 {
            world.jump(creature).expect("the creature exists");
            break;
        }
        world.step();
    }
    world
        .set_intent(creature, then)
        .expect("the creature exists");
    let mut mantled = false;
    for _ in 0..60 {
        world.step();
        mantled |= motion(&world, creature).mantling;
    }
    (
        world.position_of(creature).expect("the creature exists"),
        mantled,
    )
}

#[test]
fn a_walking_jump_clears_the_trench_and_a_hop_does_not() {
    let jumped = run_up_and_jump(FULL_HOLD);
    let hopped = run_up_and_jump(0);

    assert!(
        jumped.x.metres() > EDGE + TRENCH,
        "cleared it, at {jumped:?}"
    );
    assert!(jumped.z.metres().abs() <= 1e-9, "on the far side");
    assert!(
        (hopped.z.metres() + 1.25).abs() <= 1e-9,
        "a hop falls in: {hopped:?}"
    );
}

// R7b: The mantle stub (point 11, owner 2027-01-01; THROWAWAY until 4.4's grip, #201).

#[test]
fn a_hop_held_towards_the_far_side_catches_its_edge_and_climbs_out() {
    let (jumped, jump_mantled) = run_up_and_jump_then(FULL_HOLD, Intent::Move(east()));
    let (hopped, mantled) = run_up_and_jump_then(0, Intent::Move(east()));

    assert!(!jump_mantled, "a full jump clears it in flight");
    assert!(jumped.x.metres() > EDGE + TRENCH && jumped.z.metres().abs() <= 1e-9);
    assert!(mantled, "the hop caught the far edge");
    assert!(
        hopped.x.metres() > EDGE + TRENCH && hopped.z.metres().abs() <= 1e-9,
        "and climbed out onto the far side: {hopped:?}"
    );
}

/// The floor with a block across the way east from x 0.75 m to 9 m, its top at `top`; the body
/// starts 0.75 m short of its face, walks at it holding a full jump for `FULL_HOLD` ticks, and
/// means `then` as it lets go. Every tick's motion for three seconds after.
fn jump_at_a_block(top: f64, then: Intent) -> Vec<Motion> {
    let mut terrain = floor();
    fill(&mut terrain, (0.75, -3.0, 0.0), (9.0, 3.0, top));
    let (mut world, creature) = world_on(terrain, at(-0.25, 0.0, 0.0), MASS);
    world
        .set_intent(creature, Intent::Move(east()))
        .expect("the creature exists");
    world.begin_jump(creature).expect("the creature exists");
    for _ in 0..FULL_HOLD {
        world.step();
    }
    world.jump(creature).expect("the creature exists");
    world
        .set_intent(creature, then)
        .expect("the creature exists");
    (0..90)
        .map(|_| {
            world.step();
            motion(&world, creature)
        })
        .collect()
}

#[test]
fn a_jump_at_a_ledge_too_high_to_clear_catches_it_and_climbs_on() {
    let reach = physique(MASS).mantle_reach.metres();
    let ledge = 1.0;
    assert!(ledge > physique(MASS).jump_clearance().metres() && ledge < reach);

    let path = jump_at_a_block(ledge, Intent::Move(east()));
    let end = path.last().copied().expect("it moved");
    let climbing = path.iter().filter(|motion| motion.mantling).count();

    assert!(
        (end.position.z.metres() - ledge).abs() <= 1e-9 && end.on_ground,
        "standing on the ledge: {end:?}"
    );
    assert!(!end.mantling, "done climbing");
    let expected = usize::try_from(MANTLE_TIME.ticks()).expect("a few dozen ticks");
    assert!(
        climbing.abs_diff(expected) <= 1,
        "the climb takes {expected} ticks, not {climbing}"
    );
}

#[test]
fn a_mantle_takes_no_control() {
    let path = jump_at_a_block(1.0, Intent::Move(east()));
    let climbing: Vec<&Motion> = path.iter().filter(|motion| motion.mantling).collect();

    assert!(!climbing.is_empty(), "it mantled");
    assert!(
        climbing
            .windows(2)
            .all(|pair| pair[1].position.z.metres() >= pair[0].position.z.metres()),
        "it only rises while it climbs"
    );
}

#[test]
fn a_ledge_out_of_reach_is_not_caught() {
    let path = jump_at_a_block(2.5, Intent::Move(east()));
    let end = path.last().copied().expect("it moved");

    assert!(path.iter().all(|motion| !motion.mantling));
    assert!(
        end.position.z.metres().abs() <= 1e-9,
        "back on the floor: {end:?}"
    );
}

#[test]
fn a_ledge_is_caught_only_while_moving_towards_it() {
    let path = jump_at_a_block(1.0, Intent::Stop);
    let end = path.last().copied().expect("it moved");

    assert!(path.iter().all(|motion| !motion.mantling));
    assert!(
        end.position.z.metres().abs() <= 1e-9,
        "back on the floor: {end:?}"
    );
}

#[test]
fn walking_into_a_ledge_does_not_mantle() {
    let mut terrain = floor();
    fill(&mut terrain, (0.75, -3.0, 0.0), (3.0, 3.0, 1.0));
    let (mut world, creature) = world_on(terrain, at(0.0, 0.0, 0.0), MASS);
    world
        .set_intent(creature, Intent::Move(east()))
        .expect("the creature exists");

    let mut mantled = false;
    for _ in 0..90 {
        world.step();
        mantled |= motion(&world, creature).mantling;
    }

    assert!(!mantled);
    assert!(
        height(&world, creature).abs() <= 1e-9,
        "at the ledge's foot"
    );
}

#[test]
fn a_jump_needs_the_ground_or_a_moment_after() {
    let (mut in_the_air, creature) = world_on(floor(), at(0.0, 0.0, 3.0), MASS);
    in_the_air.step();
    let rose = jump_held(&mut in_the_air, creature, FULL_HOLD);
    assert!(rose < 3.0, "a jump in mid-air does nothing");

    let (mut at_the_edge, walker) = world_on(trench(), at(EDGE - 0.03, 0.0, 0.0), MASS);
    at_the_edge
        .set_intent(walker, Intent::Move(east()))
        .expect("the creature exists");
    at_the_edge.begin_jump(walker).expect("the creature exists");
    while at_the_edge.motion_of(walker).expect("exists").on_ground {
        at_the_edge.step();
    }
    at_the_edge.step();
    at_the_edge.jump(walker).expect("the creature exists");
    let velocity = at_the_edge.motion_of(walker).expect("exists").velocity;
    assert!(velocity.z() > 0.0, "just past the edge it still jumps");
}

#[test]
fn a_ceiling_stops_a_jump() {
    let mut terrain = floor();
    fill(&mut terrain, (-10.0, -10.0, 2.0), (10.0, 10.0, 2.5));
    let (mut world, creature) = world_on(terrain, at(0.0, 0.0, 0.0), MASS);

    let rose = jump_held(&mut world, creature, FULL_HOLD);

    // The head stops 0.2 m up; the legs still tuck beneath it (point 10).
    assert!(
        rose <= 0.2 + full_tuck() + 1e-9,
        "its head stopped at the ceiling: its feet rose {rose} m"
    );
}

#[test]
fn a_jump_is_committed_in_the_air() {
    let (mut world, creature) = standing();
    world.begin_jump(creature).expect("the creature exists");
    world.jump(creature).expect("the creature exists");
    world
        .set_intent(creature, Intent::Move(east()))
        .expect("the creature exists");

    for _ in 0..5 {
        world.step();
    }

    let motion = world.motion_of(creature).expect("the creature exists");
    assert!(!motion.on_ground, "still in the air");
    assert!(motion.velocity.x().abs() <= 1e-12, "no steering");
}

// R9: The trial's styles (THROWAWAY until the owner chooses, point 3).

fn trying(world: &mut World, creature: EntityId, trial: Trial) {
    world
        .set_trial(creature, trial)
        .expect("the creature exists");
}

#[test]
fn the_release_style_cuts_the_rise() {
    let (mut full, one) = standing();
    trying(
        &mut full,
        one,
        Trial {
            jump: JumpStyle::ReleaseCutsRise,
            ..Trial::default()
        },
    );
    full.begin_jump(one).expect("the creature exists");
    let held = peak(&mut full, one);

    let (mut cut, other) = standing();
    trying(
        &mut cut,
        other,
        Trial {
            jump: JumpStyle::ReleaseCutsRise,
            ..Trial::default()
        },
    );
    let released = jump_held(&mut cut, other, 3);

    assert!(
        (held - full_height(MASS)).abs() <= 0.01,
        "held, the full jump"
    );
    assert!(
        released < held - 0.05,
        "released early, lower: {released} m"
    );
}

#[test]
fn the_fixed_style_jumps_at_the_press() {
    let (mut world, creature) = standing();
    trying(
        &mut world,
        creature,
        Trial {
            jump: JumpStyle::Fixed,
            ..Trial::default()
        },
    );

    world.begin_jump(creature).expect("the creature exists");
    let rose = peak(&mut world, creature);

    assert!((rose - full_height(MASS)).abs() <= 0.01, "rose {rose} m");
}

#[test]
fn steering_in_the_air_follows_the_move_at_its_share() {
    let (mut world, creature) = standing();
    trying(
        &mut world,
        creature,
        Trial {
            air_steering: 0.3,
            ..Trial::default()
        },
    );
    world.begin_jump(creature).expect("the creature exists");
    for _ in 0..FULL_HOLD {
        world.step();
    }
    world.jump(creature).expect("the creature exists");
    world
        .set_intent(creature, Intent::Move(east()))
        .expect("the creature exists");

    for _ in 0..12 {
        world.step();
    }

    let velocity = world.motion_of(creature).expect("exists").velocity;
    assert!(
        (velocity.x() - 0.3 * walk_speed()).abs() <= 1e-9,
        "at its share: {velocity:?}"
    );
}

#[test]
fn unweighted_walking_is_instant() {
    let (mut world, creature) = standing();
    trying(
        &mut world,
        creature,
        Trial {
            weighted: false,
            ..Trial::default()
        },
    );
    world
        .set_intent(creature, Intent::Move(east()))
        .expect("the creature exists");

    world.step();

    let velocity = world.motion_of(creature).expect("exists").velocity;
    assert!((velocity.x() - walk_speed()).abs() <= 1e-9, "at once: {velocity:?}");
}

#[test]
fn the_trial_starts_as_the_settled_jump() {
    assert_eq!(
        Trial::default(),
        Trial {
            jump: JumpStyle::SetBeforeTakeOff,
            air_steering: 0.0,
            weighted: true,
        }
    );
}

// Answers to #193's mutants: the jump's arithmetic and its guards, exactly.

fn vertical_speed(world: &World, creature: EntityId) -> f64 {
    motion(world, creature).velocity.z()
}

#[test]
fn a_half_hold_launches_with_the_share_between_a_hop_and_the_full_push() {
    let (mut world, creature) = standing();
    world.begin_jump(creature).expect("the creature exists");
    for _ in 0..FULL_HOLD / 2 {
        world.step();
    }

    world.jump(creature).expect("the creature exists");

    let share = HOP + (1.0 - HOP) * 0.5;
    let expected = strength() * PUSH_TIME.seconds() * share / MASS;
    let rise = vertical_speed(&world, creature);
    assert!(
        (rise - expected).abs() < 1e-9,
        "launched at {rise} m/s, not {expected}"
    );
}

fn releasing_style() -> (World, EntityId) {
    let (mut world, creature) = standing();
    trying(
        &mut world,
        creature,
        Trial {
            jump: JumpStyle::ReleaseCutsRise,
            ..Trial::default()
        },
    );
    world.begin_jump(creature).expect("the creature exists");
    (world, creature)
}

#[test]
fn a_release_cuts_a_rise_once() {
    let (mut world, creature) = releasing_style();
    world.step();
    let rising = vertical_speed(&world, creature);

    world.jump(creature).expect("the creature exists");
    let cut = vertical_speed(&world, creature);
    world.jump(creature).expect("the creature exists");

    assert!(
        (cut - rising * CUT).abs() < 1e-9,
        "cut to {CUT} of {rising}: {cut}"
    );
    assert!(
        (vertical_speed(&world, creature) - cut).abs() < 1e-12,
        "a second release cuts nothing"
    );
}

#[test]
fn a_release_after_the_peak_cuts_nothing() {
    let (mut world, creature) = releasing_style();
    while vertical_speed(&world, creature) > 0.0 {
        world.step();
    }
    world.step();
    let falling = vertical_speed(&world, creature);

    world.jump(creature).expect("the creature exists");

    assert!(falling < 0.0);
    assert!(
        (vertical_speed(&world, creature) - falling).abs() < 1e-12,
        "the fall kept"
    );
}

#[test]
fn the_trial_is_kept_by_creature() {
    let (mut world, creature) = standing();
    let other = World::new(floor(), materials());
    let tried = Trial {
        jump: JumpStyle::Fixed,
        air_steering: 0.25,
        weighted: false,
    };

    let before = world.trial_of(creature);
    trying(&mut world, creature, tried);

    assert_eq!(before, Some(Trial::default()));
    assert_eq!(world.trial_of(creature), Some(tried));
    assert_eq!(other.trial_of(creature), None, "no creature, no trial");
}
