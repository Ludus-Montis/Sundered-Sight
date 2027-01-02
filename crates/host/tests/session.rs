//! Spec 0006, 3a.3 R1–R5: the session drives the character (`specs/0006-the-split.md`).
//!
//! Written before the implementation. Every world here is a flat soil floor with its top at
//! 0 m. The character, the repository's biped from content, stands at the origin and walks at
//! its body's walking speed, about 1.5 m/s (spec 0184, 4.2), 30 ticks a second. Positions are read from the updates, never from the world, and compared within
//! `TOLERANCE`. Shown positions are blended between the last two ticks, so they trail the
//! newest tick: the tests compare how far the character is shown to move between two
//! moments, not where it is.
//!
//! Since 3a.4 the session sends only what changed, so the tests watch it as a frontend
//! does (`Watched`), keeping what each belief was last drawn as, and they follow the
//! character's own belief: presences, never places. Terrain is tested in `terrain.rs`.
//!
//! Spec 0184, 4.1 R10: the jump's commands and the development commands reach the world.
//! Spec 0184, 4.1 R13: the session shows the trial as a development line.
//! Spec 0184, 4.2 R25: the character's presence belief carries its own body, felt by its body
//! sense, and its pose comes in an update of its own, each frame it changes.
#![expect(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test helpers fail the test on invalid fixtures, or on a belief or observation of the wrong kind; \
              counts are asserted before indexing"
)]

use game_sim::materials::{
    Appearance, Fraction, Hardness, MaterialEntry, MaterialId, Materials, SrgbColour, Substance,
};
use std::num::NonZeroU16;
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

use api::{Command, Develop, Session, Side, Update};
use form::{BodyShape, Pose};
use game_sim::{
    terrain::Terrain,
    world::{Acuity, EntityId, JumpStyle, SenseAbility, SpawnError, Trial, World, WorldError},
};
use host::{Development, MAX_ADVANCE, PlaySession};
use perception::Knowledge;
use quantities::{
    motion::Mass,
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};
use std::sync::Arc;
use view::{Belief, BeliefContent, BeliefId, BeliefLocation};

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

const TOLERANCE: f64 = 1e-9;
const SECOND: Duration = Duration::from_secs(1);

fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).expect("test value is a coordinate")
}

fn at(x: f64, y: f64) -> WorldPosition {
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(0.0))
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a distance")
}

/// The repository's biped from content, 1.8 m tall and 80 kg, its legs its own: weighted.
fn biped() -> anatomy::Body {
    body_file::biped(
        WorldDistance::from_metres(1.8).expect("test value is a distance"),
        Mass::from_kilograms(80.0).expect("test value is a mass"),
        &[],
    )
    .expect("the repository's biped builds")
}

fn senses() -> std::collections::BTreeMap<form::SenseKind, SenseAbility> {
    [form::SenseKind::Touch, form::SenseKind::Sight]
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
    senses: std::collections::BTreeMap<form::SenseKind, SenseAbility>,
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
    let region = WorldBounds::new(
        WorldPosition::new(coordinate(-10.0), coordinate(-10.0), coordinate(-1.0)),
        at(10.0, 10.0),
    )
    .expect("test bounds are ordered");
    terrain
        .fill(region, soil())
        .expect("test fills have volume");
    World::new(terrain, materials())
}

fn spawn(world: &mut World, x: f64, y: f64) -> EntityId {
    unweighted(world, at(x, y), senses()).expect("the floor is within reach")
}

/// A session watched as a frontend watches it: it does what each update says, and keeps
/// what it last drew for each belief.
struct Watched {
    session: PlaySession,
    drawn: BTreeMap<BeliefId, Belief>,
    /// The latest pose sent for each belief with a body (spec 0184, 4.2 R25).
    posed: BTreeMap<BeliefId, Pose>,
}

impl Watched {
    /// Watches `session` as a frontend would.
    fn of(session: PlaySession) -> Self {
        Self {
            session,
            drawn: BTreeMap::new(),
            posed: BTreeMap::new(),
        }
    }

    fn new(world: World, character: EntityId) -> Self {
        Self {
            session: PlaySession::new(world, character, Knowledge::default())
                .expect("the character is a creature"),
            drawn: BTreeMap::new(),
            posed: BTreeMap::new(),
        }
    }

    fn command(&mut self, command: Command) {
        self.session.command(command);
    }

    fn advance(&mut self, elapsed: Duration) {
        self.session.advance(elapsed);
    }

    /// The session's updates, done as a frontend would do them.
    fn updates(&mut self) -> Vec<Update> {
        let updates = self.session.updates();
        for update in &updates {
            match update {
                Update::Add(belief) | Update::Change(belief) => {
                    self.drawn.insert(belief.id, belief.clone());
                }
                Update::Remove(id) => {
                    self.drawn.remove(id);
                    self.posed.remove(id);
                }
                Update::Pose { id, pose } => {
                    self.posed.insert(*id, pose.clone());
                }
                Update::Development(_) => {}
            }
        }
        updates
    }
}

fn play_session() -> PlaySession {
    let mut world = floor_world();
    let character = spawn(&mut world, 0.0, 0.0);
    PlaySession::new(world, character, Knowledge::default()).expect("the character is a creature")
}

/// A session driving a character at the origin, alone on the floor.
fn session() -> Watched {
    let mut world = floor_world();
    let character = spawn(&mut world, 0.0, 0.0);
    Watched::new(world, character)
}

fn east() -> Command {
    Command::Move(Direction::from_components(1.0, 0.0, 0.0).expect("test value is a direction"))
}

fn is_presence(belief: &Belief) -> bool {
    matches!(belief.content, BeliefContent::Presence { .. })
}

/// The beliefs of presences the updates carry; removals carry none.
fn presences(updates: &[Update]) -> Vec<Belief> {
    updates
        .iter()
        .filter_map(|update| match update {
            Update::Add(belief) | Update::Change(belief) => Some(belief),
            Update::Remove(_) | Update::Development(_) | Update::Pose { .. } => None,
        })
        .filter(|belief| is_presence(belief))
        .cloned()
        .collect()
}

/// Where a belief places its thing, and how precisely.
fn placed(belief: &Belief) -> (WorldPosition, WorldDistance) {
    let BeliefContent::Presence { location, .. } = belief.content else {
        panic!("only presences are placed: {belief:?}");
    };
    let BeliefLocation::At { at, precision } = location;
    (at, precision)
}

/// Lets `time` of real time pass in calls of at most `MAX_ADVANCE`, as a frontend's frames
/// would, so none of it is capped away.
fn play(session: &mut Watched, time: Duration) {
    let mut left = time;
    while !left.is_zero() {
        let frame = left.min(MAX_ADVANCE);
        session.advance(frame);
        left -= frame;
    }
}

/// Where the session shows the only presence the character believes in, now.
fn shown(session: &mut Watched) -> (f64, f64) {
    session.updates();
    let believed: Vec<&Belief> = session.drawn.values().filter(|b| is_presence(b)).collect();
    assert_eq!(
        believed.len(),
        1,
        "the character believes in one presence: itself"
    );
    let (at, _) = placed(believed.first().expect("asserted one belief"));
    (at.x.metres(), at.y.metres())
}

/// How fast the biped walks, in metres a second: its body's (spec 0184, 4.2).
fn walk() -> f64 {
    game_sim::world::Physique::of(&biped(), senses())
        .walking_speed
        .metres_per_second()
}

fn assert_moved(from: (f64, f64), to: (f64, f64), by: (f64, f64)) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    assert!(
        (dx - by.0).abs() < TOLERANCE && (dy - by.1).abs() < TOLERANCE,
        "moved by ({dx}, {dy}), expected ({}, {})",
        by.0,
        by.1
    );
}

// R1: Real time becomes whole ticks.

#[test]
fn each_second_of_play_is_thirty_ticks() {
    let mut session = session();
    session.command(east());
    play(&mut session, SECOND);
    let before = shown(&mut session);

    play(&mut session, SECOND);

    assert_moved(before, shown(&mut session), (walk(), 0.0));
}

#[test]
fn time_left_over_is_carried_to_the_next_call() {
    let mut in_steps = session();
    let mut at_once = session();
    in_steps.command(east());
    at_once.command(east());

    for _ in 0..4 {
        in_steps.advance(Duration::from_millis(10));
    }
    at_once.advance(Duration::from_millis(40));

    assert_eq!(in_steps.updates(), at_once.updates());
}

#[test]
fn a_frame_of_a_thirtieth_of_a_second_is_one_tick() {
    // A `Duration` can't hold 1/30 s: it rounds to 33 333 333 ns, as Bevy's 30 Hz fixed
    // timestep does. Thirty such frames are still thirty ticks, as one second is.
    let frame = Duration::from_secs_f64(1.0 / 30.0);
    let mut in_frames = session();
    let mut in_a_second = session();
    in_frames.command(east());
    in_a_second.command(east());

    for _ in 0..30 {
        in_frames.advance(frame);
    }
    play(&mut in_a_second, SECOND);

    assert_eq!(in_frames.updates(), in_a_second.updates());
}

#[test]
fn nothing_moves_without_advancing() {
    let mut session = session();
    session.command(east());
    play(&mut session, SECOND);
    let before = shown(&mut session);

    session.command(east());

    assert_moved(before, shown(&mut session), (0.0, 0.0));
}

#[test]
fn a_long_stall_advances_no_more_than_the_cap() {
    let mut stalled = session();
    let mut capped = session();
    stalled.command(east());
    capped.command(east());

    stalled.advance(3 * SECOND);
    capped.advance(MAX_ADVANCE);

    assert_eq!(stalled.updates(), capped.updates());
}

// R2: Commands steer the character.

#[test]
fn move_moves_the_character_that_way() {
    let mut session = session();
    session.command(east());
    play(&mut session, SECOND);
    let before = shown(&mut session);

    play(&mut session, SECOND);

    let after = shown(&mut session);
    assert!(after.0 > before.0, "it moved east");
    assert_moved(before, after, (walk(), 0.0));
}

#[test]
fn stop_stops_the_character() {
    let mut session = session();
    session.command(east());
    play(&mut session, SECOND);
    session.command(Command::Stop);
    play(&mut session, SECOND);
    let stopped = shown(&mut session);

    play(&mut session, SECOND);

    assert_moved(stopped, shown(&mut session), (0.0, 0.0));
}

// R3: Updates tell the frontend what to do.

#[test]
fn the_first_updates_add_the_character_where_it_stands() {
    let mut world = floor_world();
    let character = spawn(&mut world, 1.5, -2.0);
    let stands = world.position_of(character).expect("the character exists");
    let mut session = Watched::new(world, character);

    let updates = session.updates();

    assert!(updates.iter().all(|update| matches!(
        update,
        // The character's first pose comes with it (spec 0184, 4.2 R25).
        Update::Add(_) | Update::Development(_) | Update::Pose { .. }
    )));
    let added = presences(&updates);
    assert_eq!(added.len(), 1);
    assert_eq!(placed(&added[0]), (stands, WorldDistance::ZERO));
}

#[test]
fn later_updates_change_the_same_belief() {
    let mut session = session();
    session.command(east());
    let updates = session.updates();
    let Some(Update::Add(first)) = updates.first() else {
        panic!("the first update adds the character, got {updates:?}");
    };

    for _ in 0..3 {
        play(&mut session, SECOND);
        let updates = session.updates();

        // Walking also feels new ground underfoot (spec 0130, 3b.2): those patches are added.
        // The development line (spec 0184 R13) is no belief.
        // Its pose comes in an update of its own (spec 0184, 4.2 R25).
        let beliefs = updates
            .iter()
            .filter(|update| !matches!(update, Update::Development(_) | Update::Pose { .. }));
        let (patches, changed): (Vec<&Update>, Vec<&Update>) = beliefs.partition(|update| {
            matches!(update, Update::Add(belief) if matches!(belief.content, BeliefContent::Patch { .. }))
        });
        assert!(
            !patches.is_empty(),
            "new ground is felt as the character walks"
        );
        assert_eq!(changed.len(), 1, "only the walking character changed");
        let Some(Update::Change(belief)) = changed.first() else {
            panic!("expected a change, got {updates:?}");
        };
        assert_eq!(belief.id, first.id);
    }
}

#[test]
fn every_creature_in_the_room_is_reported() {
    let mut world = floor_world();
    let character = spawn(&mut world, 0.0, 0.0);
    let other = spawn(&mut world, 3.0, 1.0);
    let stands = |id| world.position_of(id).expect("the creature exists");
    let expected = [stands(character), stands(other)];
    let mut session = Watched::new(world, character);

    let updates = session.updates();

    assert!(updates.iter().all(|update| matches!(
        update,
        // The character's first pose comes with it (spec 0184, 4.2 R25).
        Update::Add(_) | Update::Development(_) | Update::Pose { .. }
    )));
    let added = presences(&updates);
    assert_eq!(added.len(), 2);
    for position in expected {
        assert_eq!(
            added
                .iter()
                .filter(|belief| placed(belief).0 == position)
                .count(),
            1
        );
    }
    let ids: BTreeSet<BeliefId> = added.iter().map(|belief| belief.id).collect();
    assert_eq!(ids.len(), 2);
}

// R4: Positions are blended between ticks.

#[test]
fn positions_are_blended_between_ticks() {
    let mut session = session();
    session.command(east());
    play(&mut session, SECOND);
    let on_a_tick = shown(&mut session);

    // 50 ms is one and a half ticks: one whole tick and half a tick's blend.
    session.advance(Duration::from_millis(50));

    assert_moved(on_a_tick, shown(&mut session), (1.5 * walk() / 30.0, 0.0));
}

// R5: A session is deterministic, thread-safe, and only for a creature.

/// A walk east, then north, then a stop, in uneven frames; returns every update.
fn a_played_walk() -> Vec<Vec<Update>> {
    let mut session = session();
    let north = Command::Move(
        Direction::from_components(0.0, 1.0, 0.0).expect("test value is a direction"),
    );
    let mut played = vec![session.updates()];
    for (frame, command) in [(7, east()), (23, north), (16, Command::Stop)] {
        session.command(command);
        for _ in 0..20 {
            session.advance(Duration::from_millis(frame));
            played.push(session.updates());
        }
    }
    played
}

#[test]
fn the_same_play_gives_the_same_updates() {
    assert_eq!(a_played_walk(), a_played_walk());
}

#[test]
fn a_play_session_is_a_thread_safe_session() {
    fn thread_safe<T: Send + Sync + ?Sized>(_: &T) {}

    let held: Box<dyn Session> = Box::new(play_session());

    thread_safe(&*held);
}

#[test]
fn a_session_needs_a_creature_to_drive() {
    // Ids are deterministic, so the second creature of another world is unknown here.
    let mut world = floor_world();
    spawn(&mut world, 0.0, 0.0);
    let mut other = floor_world();
    spawn(&mut other, 0.0, 0.0);
    let stranger = spawn(&mut other, 1.0, 0.0);

    assert_eq!(
        PlaySession::new(world, stranger, Knowledge::default()).err(),
        Some(WorldError::UnknownEntity)
    );
}

// --- Spec 0184, 4.1 R10: the jump's commands and the development commands ---

/// A session whose character has the character's real legs, its body's strength for 80 kg, so
/// a push isn't cancelled within a tick and walking takes time to reach its speed.
fn real_session() -> Watched {
    let mut world = floor_world();
    let character = world
        .spawn_creature(
            WorldPosition::new(coordinate(0.0), coordinate(0.0), coordinate(0.0)),
            biped(),
            senses(),
        )
        .expect("the floor is free");
    Watched::new(world, character)
}

/// How high the session shows the character's feet, now.
fn shown_height(session: &mut Watched) -> f64 {
    session.updates();
    let believed = session
        .drawn
        .values()
        .find(|b| is_presence(b))
        .expect("the character believes in itself");
    placed(believed).0.z.metres()
}

#[test]
fn jump_commands_make_the_character_jump() {
    let mut session = real_session();

    session.command(Command::BeginJump);
    play(&mut session, Duration::from_millis(300));
    session.command(Command::Jump);
    play(&mut session, Duration::from_millis(300));

    assert!(shown_height(&mut session) > 0.2, "it is in the air");
}

#[test]
fn development_pushes_come_from_each_side_of_the_facing() {
    // The character starts facing north (+y).
    for (side, way) in [
        (Side::Front, (0.0, -1.0)),
        (Side::Behind, (0.0, 1.0)),
        (Side::Left, (1.0, 0.0)),
        (Side::Right, (-1.0, 0.0)),
    ] {
        let mut session = real_session();
        let before = shown(&mut session);

        session.command(Command::Develop(Develop::Push(side)));
        play(&mut session, Duration::from_millis(500));

        let after = shown(&mut session);
        let (dx, dy) = (after.0 - before.0, after.1 - before.1);
        assert!(
            dx * way.0 + dy * way.1 > 0.005 && (dx * way.1 - dy * way.0).abs() < 1e-9,
            "a push from {side:?} moved it by ({dx}, {dy}), not along {way:?}"
        );
    }
}

#[test]
fn development_toggles_change_the_trial() {
    // Release cuts the rise launches at the press: one cycle from the settled style.
    let mut cycled = real_session();
    cycled.command(Command::Develop(Develop::CycleJumpStyle));
    cycled.command(Command::BeginJump);
    play(&mut cycled, Duration::from_millis(300));
    assert!(shown_height(&mut cycled) > 0.2, "jumped at the press");

    // Unweighted, walking reaches its speed at once.
    let mut unweighted = real_session();
    unweighted.command(Command::Develop(Develop::ToggleWeighted));
    let before = shown(&mut unweighted);
    unweighted.command(east());
    play(&mut unweighted, Duration::from_millis(200));
    let after = shown(&mut unweighted);
    let mut weighted = real_session();
    let start = shown(&mut weighted);
    weighted.command(east());
    play(&mut weighted, Duration::from_millis(200));
    let went = shown(&mut weighted);
    assert!(
        after.0 - before.0 > went.0 - start.0 + 0.05,
        "unweighted walking went further in the same time"
    );
}

// --- Spec 0184, 4.1 R13: the trial shown as a development line ---

/// The development lines among `updates`.
fn development_lines(updates: &[Update]) -> Vec<String> {
    updates
        .iter()
        .filter_map(|update| match update {
            Update::Development(line) => Some(line.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_session_shows_the_trial_as_a_development_line() {
    let mut session = real_session();

    let first = development_lines(&session.updates());
    let again = development_lines(&session.updates());
    session.command(Command::Develop(Develop::CycleJumpStyle));
    session.command(Command::Develop(Develop::ToggleAirSteering));
    session.command(Command::Develop(Develop::ToggleWeighted));
    let changed = development_lines(&session.updates());

    let [first] = first.as_slice() else {
        panic!("one line from the start, not {first:?}");
    };
    for shown in ["set before take-off", "air steering off", "weighted on"] {
        assert!(first.contains(shown), "{first:?} shows {shown:?}");
    }
    assert!(
        again.is_empty(),
        "shown again only once it changes: {again:?}"
    );
    let [changed] = changed.as_slice() else {
        panic!("one line for the changes, not {changed:?}");
    };
    for shown in ["release cuts the rise", "air steering on", "weighted off"] {
        assert!(changed.contains(shown), "{changed:?} shows {shown:?}");
    }
}

#[test]
fn the_development_line_shows_the_characters_speed() {
    let mut session = real_session();
    let standing = development_lines(&session.updates());

    session.command(east());
    play(&mut session, SECOND);
    let walking = development_lines(&session.updates());

    assert!(
        standing.iter().any(|line| line.contains("speed 0.0 m/s")),
        "standing still: {standing:?}"
    );
    assert!(
        walking
            .last()
            .is_some_and(|line| line.contains("speed 1.5 m/s")),
        "at walking speed: {walking:?}"
    );
}

// Spec 0184, 4.1 point 12: the reset key.

#[test]
fn a_development_reset_returns_the_character_to_where_it_began() {
    let mut session = real_session();
    let began = shown(&mut session);
    session.command(east());
    play(&mut session, SECOND);
    assert!(shown(&mut session).0 > began.0 + 0.5, "it walked away");

    session.command(Command::Develop(Develop::Reset));
    session.command(Command::Stop);
    play(&mut session, SECOND);

    let back = shown(&mut session);
    assert!(
        (back.0 - began.0).abs() < 1e-9 && (back.1 - began.1).abs() < 1e-9,
        "back where it began: {back:?}, not {began:?}"
    );
}

// Spec 0184, 4.1 point 13: the trial the session starts in.

#[test]
fn a_session_developing_with_a_trial_starts_the_character_in_it() {
    let mut world = floor_world();
    let character = spawn(&mut world, 0.0, 0.0);
    let trial = Trial {
        jump: JumpStyle::ReleaseCutsRise,
        air_steering: 0.3,
        weighted: true,
    };
    let mut session = PlaySession::new(world, character, Knowledge::default())
        .expect("the character is a creature")
        .developing_with(Development {
            trial,
            ..Development::default()
        });

    let lines = development_lines(&session.updates());

    let [line] = lines.as_slice() else {
        panic!("one line from the start, not {lines:?}");
    };
    assert!(
        line.contains("release cuts the rise") && line.contains("air steering on"),
        "{line:?}"
    );
}

// Spec 0184, 4.1 point 9: the character faces where the camera looks.

/// How far east a real session's character walks in a second, told to look along `x`, `y`.
fn walked_east_looking(x: f64, y: f64) -> f64 {
    let mut session = real_session();
    let before = shown(&mut session);
    session.command(Command::Face(
        Direction::from_components(x, y, 0.0).expect("test value is a direction"),
    ));
    session.command(east());
    play(&mut session, SECOND);
    shown(&mut session).0 - before.0
}

#[test]
fn face_turns_the_character_to_look_and_walk_sideways_slower() {
    let ahead = walked_east_looking(1.0, 0.0);
    let sideways = walked_east_looking(0.0, 1.0);

    assert!(
        sideways < ahead - 0.2,
        "looking north it walks east slower: {sideways} m against {ahead} m"
    );
}

// Spec 0184, 4.1 R13: the development line shows the build and where the character is.

#[test]
fn the_development_line_shows_the_build_and_the_characters_position() {
    let mut world = floor_world();
    let character = spawn(&mut world, 1.5, -2.0);
    let mut session = PlaySession::new(world, character, Knowledge::default())
        .expect("the character is a creature")
        .built("pr9-abc1234 fix/air-corners".to_owned());

    let lines = development_lines(&session.updates());

    let [line] = lines.as_slice() else {
        panic!("one line from the start, not {lines:?}");
    };
    assert!(
        line.contains("Build pr9-abc1234 fix/air-corners"),
        "{line:?}"
    );
    assert!(line.contains("at (1.50, -2.00, 0.00)"), "{line:?}");
}

#[test]
fn the_development_line_follows_the_character() {
    let mut session = real_session();
    let first = development_lines(&session.updates());

    session.command(east());
    play(&mut session, SECOND);
    let walked = development_lines(&session.updates());

    assert!(
        first
            .iter()
            .any(|line| line.contains("at (0.00, 0.00, 0.00)")),
        "{first:?}"
    );
    assert!(
        walked
            .last()
            .is_some_and(|line| !line.contains("at (0.00,")),
        "it moved on: {walked:?}"
    );
}

// Spec 0184, 4.1 R13: the development line shows the facing, and the look and the move the
// session was told, as compass degrees: 0 north, 90 east.

#[test]
fn the_development_line_shows_the_facing_the_look_and_the_move() {
    let mut session = real_session();
    let first = development_lines(&session.updates());

    session.command(Command::Face(
        Direction::from_components(1.0, 0.0, 0.0).expect("test value is a direction"),
    ));
    session.command(east());
    play(&mut session, SECOND);
    let turned = development_lines(&session.updates());

    let first = first.last().expect("a line from the start");
    assert!(
        first.contains("facing 0°") && first.contains("look none") && first.contains("moving none"),
        "{first:?}"
    );
    let turned = turned.last().expect("a line after turning");
    for shown in ["facing 90°", "look 90°", "moving 90°"] {
        assert!(turned.contains(shown), "{turned:?} shows {shown:?}");
    }
}

// Spec 0184, 4.1 point 14: the run.

#[test]
fn running_walks_the_character_further() {
    let walked = {
        let mut session = real_session();
        let before = shown(&mut session);
        session.command(east());
        play(&mut session, SECOND);
        shown(&mut session).0 - before.0
    };
    let mut session = real_session();
    let before = shown(&mut session);
    session.command(Command::Run(true));
    session.command(east());
    play(&mut session, SECOND);
    let ran = shown(&mut session).0 - before.0;

    assert!(ran > walked + 0.5, "ran {ran} m against {walked} m");
}

// Answers to #193's, #209's and #211's mutants in the host.

#[test]
fn development_pushes_come_from_the_sides_of_any_facing() {
    // Facing north-east, a push from the front moves the character south-west, and one from
    // its left moves it to its right, south-east.
    let half = std::f64::consts::FRAC_1_SQRT_2;
    for (side, way) in [(Side::Front, (-half, -half)), (Side::Left, (half, -half))] {
        let mut session = real_session();
        session.command(Command::Face(
            Direction::from_components(1.0, 1.0, 0.0).expect("test value is a direction"),
        ));
        play(&mut session, SECOND);
        let before = shown(&mut session);

        session.command(Command::Develop(Develop::Push(side)));
        play(&mut session, Duration::from_millis(500));

        let after = shown(&mut session);
        let (dx, dy) = (after.0 - before.0, after.1 - before.1);
        assert!(
            dx * way.0 + dy * way.1 > 0.005 && (dx * way.1 - dy * way.0).abs() < 1e-9,
            "a push from {side:?} moved it by ({dx}, {dy}), not along {way:?}"
        );
    }
}

#[test]
fn air_steering_toggles_on_and_off_again() {
    let mut session = real_session();
    let _ = session.updates();

    session.command(Command::Develop(Develop::ToggleAirSteering));
    let on = development_lines(&session.updates());
    session.command(Command::Develop(Develop::ToggleAirSteering));
    let off = development_lines(&session.updates());

    assert!(
        on.last()
            .is_some_and(|line| line.contains("air steering on")),
        "{on:?}"
    );
    assert!(
        off.last()
            .is_some_and(|line| line.contains("air steering off")),
        "{off:?}"
    );
}

#[test]
fn a_session_pushes_with_the_size_it_develops_with() {
    let pushed_by = |development: Development| {
        let mut world = floor_world();
        let character = world
            .spawn_creature(
                WorldPosition::new(coordinate(0.0), coordinate(0.0), coordinate(0.0)),
                biped(),
                senses(),
            )
            .expect("the floor is free");
        let session = PlaySession::new(world, character, Knowledge::default())
            .expect("the character is a creature")
            .developing_with(development);
        let mut watched = Watched::of(session);
        let before = shown(&mut watched);
        watched.command(Command::Develop(Develop::Push(Side::Behind)));
        play(&mut watched, SECOND);
        shown(&mut watched).1 - before.1
    };

    let light = pushed_by(Development {
        push: 80.0,
        ..Development::default()
    });
    let heavy = pushed_by(Development::default());

    assert!(
        light < heavy - 0.05,
        "80 N·s went {light} m, the default {heavy} m"
    );
}

#[test]
fn the_development_line_says_when_the_move_stops_and_the_run_starts_and_ends() {
    let mut session = real_session();
    session.command(east());
    let _ = session.updates();

    session.command(Command::Stop);
    let stopped = development_lines(&session.updates());
    session.command(Command::Run(true));
    let running = development_lines(&session.updates());
    session.command(Command::Run(false));
    let walking = development_lines(&session.updates());

    assert!(
        stopped
            .last()
            .is_some_and(|line| line.contains("moving none")),
        "{stopped:?}"
    );
    assert!(
        running
            .last()
            .is_some_and(|line| line.contains("· running")),
        "{running:?}"
    );
    assert!(
        walking.last().is_some_and(|line| !line.contains("running")),
        "{walking:?}"
    );
}

// Spec 0184 R25: the character knows its own body; its pose is sent as it changes.

/// The body a presence belief carries as the character's own, if it does.
fn own_body(belief: &Belief) -> Option<&Arc<BodyShape>> {
    match &belief.content {
        BeliefContent::Presence { own_body, .. } => own_body.as_ref(),
        _ => None,
    }
}

/// The pose updates among `updates`, by belief.
fn poses(updates: &[Update]) -> Vec<(BeliefId, Pose)> {
    updates
        .iter()
        .filter_map(|update| match update {
            Update::Pose { id, pose } => Some((*id, pose.clone())),
            _ => None,
        })
        .collect()
}

/// The character's own belief's id: the one presence with its own body.
fn characters(session: &Watched) -> BeliefId {
    let own: Vec<&Belief> = session
        .drawn
        .values()
        .filter(|belief| own_body(belief).is_some())
        .collect();
    assert_eq!(own.len(), 1, "one presence is the character's own body");
    own[0].id
}

#[test]
fn the_character_knows_its_own_body() {
    let mut world = floor_world();
    let character = spawn(&mut world, 0.0, 0.0);
    let other = spawn(&mut world, 3.0, 1.0);
    let shape = world
        .body_of(character)
        .expect("the character has a body")
        .shape()
        .clone();
    let (mine, theirs) = (
        world.position_of(character).expect("it exists"),
        world.position_of(other).expect("it exists"),
    );
    let mut session = Watched::new(world, character);

    let added = presences(&session.updates());

    let (own, others): (Vec<&Belief>, Vec<&Belief>) =
        added.iter().partition(|belief| own_body(belief).is_some());
    assert_eq!(own.len(), 1, "its own body, felt");
    assert_eq!(own_body(own[0]), Some(&shape), "the shape of its parts");
    assert_eq!(placed(own[0]).0, mine);
    assert_eq!(others.len(), 1, "the other, seen, with no body of its own");
    assert_eq!(placed(others[0]).0, theirs);
    assert!(
        session.posed.contains_key(&own[0].id),
        "its first pose comes with it"
    );
}

#[test]
fn the_pose_is_sent_as_it_changes() {
    let mut session = session();
    session.updates();
    play(&mut session, 3 * SECOND);
    session.updates();
    let character = characters(&session);

    for _ in 0..10 {
        session.advance(Duration::from_millis(33));
        assert_eq!(
            poses(&session.updates()),
            Vec::new(),
            "standing still, no pose is sent"
        );
    }
    session.command(east());
    for _ in 0..10 {
        session.advance(Duration::from_millis(33));
        let sent = poses(&session.updates());
        assert_eq!(sent.len(), 1, "walking, one pose a frame");
        assert_eq!(sent[0].0, character, "the character's own");
    }
}

#[test]
fn frames_pose_between_ticks() {
    let mut session = session();
    session.command(east());
    play(&mut session, SECOND);
    session.updates();
    let character = characters(&session);
    let tick = SECOND / 30;
    let mut pose_after = |advance| {
        session.advance(advance);
        session.updates();
        session
            .posed
            .get(&character)
            .expect("the character is posed")
            .clone()
    };
    let (start, half, end) = (pose_after(tick), pose_after(tick / 2), pose_after(tick / 2));
    let shape = match &session.drawn.get(&character).expect("drawn").content {
        BeliefContent::Presence {
            own_body: Some(shape),
            ..
        } => shape.clone(),
        _ => panic!("the character's own body"),
    };
    for index in 1..shape.parts().len() {
        let part = form::PartId::new(index);
        let turn = |pose: &Pose| pose.turn(part).expect("each part has a turn");
        let (whole, first, second) = (
            turn(&start).angle_to(turn(&end)).degrees(),
            turn(&start).angle_to(turn(&half)).degrees(),
            turn(&half).angle_to(turn(&end)).degrees(),
        );
        assert!(
            (first + second - whole).abs() <= 1e-4 && (first - whole / 2.0).abs() <= 1e-4,
            "half a tick on, every joint is turned half way: {first}° and {second}° of {whole}°"
        );
    }
}
