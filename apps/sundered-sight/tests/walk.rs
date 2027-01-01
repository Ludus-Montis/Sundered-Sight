//! Spec 0006, 3a.5 R6: the walk is seen as the scenario plays it (`specs/0006-the-split.md`).
//! Spec 0130, 3b.1 R4: in the world built from the repository's content.
//!
//! Written before the implementation. `scenarios/the-room.json` is replayed frame by frame
//! as a capture plays it: the client's capture plan holds the keys, the client's keys turn
//! them into a command, and `game`'s session runs one tick a frame from the second (Bevy's
//! first update starts the clock and runs none). Each leg is followed by the character's
//! presence belief, the session's only word on where it is. The session shows each tick a
//! frame later, so each leg is read a frame late; spec 0007 R10's checks then hold of what
//! is seen as they did of the world.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use std::{path::Path, time::Duration};

use api::{Session, Update};
use bevy::input::{ButtonInput, keyboard::KeyCode};
use bevy_client::{
    capture::{CaptureArgs, CapturePlan, Hold, key_named},
    keys::command_from,
};
use quantities::{
    spatial::{Direction, WorldCoordinate, WorldPosition},
    time::TICKS_PER_SECOND,
};
use view::{BeliefContent, BeliefId, BeliefLocation};

const TOLERANCE: f64 = 1e-9;

/// A leg of the walk: its keys, and where the character is seen after each of its frames.
struct Leg {
    keys: Vec<String>,
    start: (f64, f64, f64),
    path: Vec<(f64, f64, f64)>,
}

impl Leg {
    fn end(&self) -> (f64, f64, f64) {
        self.path.last().copied().unwrap_or(self.start)
    }

    /// The heights it stood at, in millimetres, in the order first reached.
    fn levels(&self) -> Vec<i64> {
        let mut levels = vec![millimetres(self.start.2)];
        for &(_, _, z) in &self.path {
            if levels.last() != Some(&millimetres(z)) {
                levels.push(millimetres(z));
            }
        }
        levels
    }

    /// How far it moved each frame, along x and y.
    fn steps(&self) -> Vec<(f64, f64)> {
        let mut before = self.start;
        self.path
            .iter()
            .map(|&point| {
                let step = (point.0 - before.0, point.1 - before.1);
                before = point;
                step
            })
            .collect()
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the room's heights are a few metres"
)]
fn millimetres(metres: f64) -> i64 {
    (metres * 1000.0).round() as i64
}

fn distance(a: (f64, f64, f64), b: (f64, f64, f64)) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) + (a.2 - b.2).powi(2)).sqrt()
}

/// The room scenario's inputs: each segment's keys and frame count.
fn the_rooms_inputs() -> Vec<(Vec<String>, u32)> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/the-room.json");
    let text = std::fs::read_to_string(path).expect("scenarios/the-room.json is readable");
    let scenario: serde_json::Value = serde_json::from_str(&text).expect("it is JSON");
    let inputs = scenario["inputs"].as_array().expect("it has inputs");
    inputs
        .iter()
        .map(|segment| {
            let keys = segment["hold"].as_array().expect("a segment holds keys");
            let keys = keys
                .iter()
                .map(|key| key.as_str().expect("a key is named").to_owned())
                .collect();
            let frames = segment["frames"].as_u64().expect("a segment has frames");
            (keys, u32::try_from(frames).expect("frames fit a u32"))
        })
        .collect()
}

/// The capture plan holding the scenario's keys on their frames, as the client reads them.
fn plan_for(inputs: &[(Vec<String>, u32)]) -> CapturePlan {
    let mut holds = Vec::new();
    let mut first = 1;
    for (keys, frames) in inputs {
        let last = first + frames - 1;
        let keys: Vec<KeyCode> = keys
            .iter()
            .map(|key| key_named(key).expect("the key is one the client maps"))
            .collect();
        if !keys.is_empty() {
            holds.push(Hold { first, last, keys });
        }
        first = last + 1;
    }
    CapturePlan::new(CaptureArgs {
        holds,
        ..CaptureArgs::default()
    })
}

/// What the session shows of the character: its presence belief, and where it is seen.
struct Seen {
    id: Option<BeliefId>,
    at: (f64, f64, f64),
}

impl Seen {
    /// Follows the character's presence through `updates`.
    fn follow(&mut self, updates: Vec<Update>) {
        for update in updates {
            let (Update::Add(belief) | Update::Change(belief)) = update else {
                continue;
            };
            let BeliefContent::Presence { location, .. } = belief.content else {
                continue;
            };
            if self.id.is_none_or(|id| id == belief.id) {
                self.id = Some(belief.id);
                self.at = metres(location);
            }
        }
    }
}

/// A believed location, in metres from the world's origin.
fn metres(location: BeliefLocation) -> (f64, f64, f64) {
    let BeliefLocation::At { at, .. } = location;
    let zero = WorldCoordinate::from_metres(0.0).expect("zero is in the world");
    let offset = WorldPosition::new(zero, zero, zero).displacement_to(at);
    (offset.x_metres(), offset.y_metres(), offset.z_metres())
}

/// Plays the room scenario's inputs into `game`'s session, and returns where the character
/// is seen before the first frame and after each, with one frame more to show the last tick.
fn replay_the_rooms_walk_as_seen(inputs: &[(Vec<String>, u32)]) -> Vec<(f64, f64, f64)> {
    let mut plan = plan_for(inputs);
    let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let mut session: Box<dyn Session> = game::session(&content).expect("the session starts");
    let mut seen = Seen {
        id: None,
        at: (0.0, 0.0, 0.0),
    };
    seen.follow(session.updates());
    assert!(seen.id.is_some(), "the character is seen from the start");
    // As the client's fixed timestep: one tick of virtual time a captured frame.
    let tick = Duration::from_secs_f64(1.0 / TICKS_PER_SECOND as f64);
    let frames: u32 = inputs.iter().map(|(_, frames)| frames).sum();
    let mut input = ButtonInput::default();
    let north = Direction::from_components(0.0, 1.0, 0.0).expect("north");
    let mut path = vec![seen.at];
    for frame in 1..=frames + 1 {
        plan.next_frame();
        plan.hold_keys(&mut input);
        // The camera starts facing north, and no scenario turns it (spec 0006, 3a.6).
        session.command(command_from(&input, north));
        // Bevy's first update starts the clock and runs no tick.
        session.advance(if frame >= 2 { tick } else { Duration::ZERO });
        seen.follow(session.updates());
        path.push(seen.at);
    }
    path
}

/// The room scenario's legs, as seen. A frame's tick is shown the frame after, so a leg of
/// frames `first..=last` is seen from after frame `first` to after frame `last + 1`.
fn replay_the_rooms_walk() -> Vec<Leg> {
    let inputs = the_rooms_inputs();
    let seen = replay_the_rooms_walk_as_seen(&inputs);
    let mut first = 1;
    let mut legs = Vec::new();
    for (keys, frames) in inputs {
        let last = first + frames as usize - 1;
        legs.push(Leg {
            keys,
            start: seen[first],
            path: seen[first + 1..=last + 1].to_vec(),
        });
        first = last + 1;
    }
    legs
}

/// The leg holding exactly `keys`, after `after` other legs holding them.
fn leg<'a>(legs: &'a [Leg], keys: &[&str], after: usize) -> &'a Leg {
    legs.iter()
        .filter(|leg| leg.keys == keys)
        .nth(after)
        .unwrap_or_else(|| panic!("no leg {after} holding {keys:?}"))
}

/// How far the character walks in a tick, and its capsule's radius: its body's, from the
/// repository's content (spec 0184, 4.2), no longer authored.
fn travel_and_radius() -> (f64, f64) {
    let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let body = game::Content::load(&content)
        .expect("the repository's content loads")
        .into_parts()
        .body;
    (
        body.walking_speed().metres_per_second() / TICKS_PER_SECOND as f64,
        body.capsule_radius().metres(),
    )
}

/// Short of a wall's face by the body's radius (spec 0130, 3b.2 R2), and no more than a tick's
/// travel and a grid spacing besides (spec 0004 R7).
fn against(wall: f64, at: f64) -> bool {
    let ((tick, radius), spacing) = (travel_and_radius(), 0.25);
    (wall - at).abs() <= radius + tick + spacing + TOLERANCE
}

/// Frames a weighted walk takes to come to rest: 80 kg on about 500 N stops from walking speed
/// in about a quarter of a second (spec 0184, 4.1 point 8).
const SETTLING_FRAMES: usize = 10;

#[test]
fn the_rooms_walk_is_seen_standing_until_told_and_opposite_keys_cancel() {
    let legs = replay_the_rooms_walk();
    let first = legs.first().expect("the walk has legs");
    for leg in [first, leg(&legs, &["a", "d"], 0)] {
        assert!(
            distance(leg.start, leg.end()) < TOLERANCE,
            "{:?} moved it from {:?} to {:?}",
            leg.keys,
            leg.start,
            leg.end()
        );
    }
    let last = legs.last().expect("the walk has legs");
    let rest = last.path[SETTLING_FRAMES - 1];
    assert!(
        distance(rest, last.end()) < TOLERANCE,
        "letting go, it came to rest at {rest:?} and stayed, not moving on to {:?}",
        last.end()
    );
}

/// A step's x and y, as across a wall and along it.
type AcrossAlong = fn((f64, f64)) -> (f64, f64);

/// Spec 0130, 3b.3a R12: a diagonal walks at walking speed, meets its wall and slides along
/// it at cos 45° of the pace (Decision 0130-4 point 5); it no longer stops dead. Weighted,
/// it speeds up to walking speed and no faster (spec 0184, 4.1 point 8).
#[test]
fn the_rooms_walk_is_seen_going_diagonally_and_sliding_along_walls() {
    let legs = replay_the_rooms_walk();
    let (tick, _) = travel_and_radius();
    let slide = tick * std::f64::consts::FRAC_1_SQRT_2;
    // Each leg's keys, its wall, and which axis of a step crosses towards that wall.
    let walls: [([&str; 2], f64, AcrossAlong); 2] = [
        (["w", "a"], 1.0, |(x, y)| (x, y)),
        (["w", "d"], 7.0, |(x, y)| (y, x)),
    ];
    for (keys, wall, across_along) in walls {
        let leg = leg(&legs, &keys, 0);
        let steps: Vec<(f64, f64)> = leg.steps().into_iter().map(across_along).collect();
        let (across, along) = steps
            .iter()
            .copied()
            .find(|&(across, along)| (across.hypot(along) - tick).abs() < TOLERANCE)
            .expect("the leg reaches walking speed");
        assert!(
            (across.abs() - along.abs()).abs() < TOLERANCE,
            "{keys:?} reached walking speed diagonally, not ({across}, {along})"
        );
        assert!(
            steps
                .iter()
                .all(|&(across, along)| across.hypot(along) <= tick + TOLERANCE),
            "{keys:?} never walked faster than walking speed: {steps:?}"
        );
        let end = across_along((leg.end().0, leg.end().1)).0;
        assert!(
            against(wall, end),
            "{keys:?} ended {end} m across, not at {wall} m"
        );
        assert!(
            steps
                .iter()
                .any(|&(across, along)| across.abs() < TOLERANCE
                    && (along.abs() - slide).abs() < 1e-6),
            "{keys:?} slid along its wall at cos 45° of the pace: {steps:?}"
        );
    }
}

#[test]
fn the_rooms_walk_is_seen_going_up_and_down_the_bed_and_both_steps() {
    let legs = replay_the_rooms_walk();
    assert_eq!(
        leg(&legs, &["w", "d"], 0).levels(),
        [0, 250, 0],
        "over the soil bed"
    );
    let up = leg(&legs, &["s"], 1);
    assert_eq!(up.levels(), [0, 500, 1000], "up the lower and upper steps");
    assert!(
        against(1.0, up.end().1),
        "against the south wall at {:?}",
        up.end()
    );
    assert_eq!(
        leg(&legs, &["a"], 0).levels(),
        [1000, 500, 0],
        "down both steps"
    );
    let east = leg(&legs, &["d"], 0);
    assert!(
        against(9.0, east.end().0),
        "against the east wall at {:?}",
        east.end()
    );
}
