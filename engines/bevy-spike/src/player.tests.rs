// THROWAWAY until 3a.5: spec 0006 3a.5's walk tests replace this replay (R5 in `game`, R6
// in the binary), and the spike goes.
use api::Command;
use bevy::input::{ButtonInput, keyboard::KeyCode};
use bevy_client::{
    capture::{CaptureArgs, CapturePlan, Hold, key_named},
    keys::command_from,
};
use game_sim::intent::Intent;

use super::*;

fn hold(first: u32, last: u32, keys: &[KeyCode]) -> Hold {
    Hold {
        first,
        last,
        keys: keys.to_vec(),
    }
}

#[test]
fn the_body_spawns_on_the_room_floor() {
    let mut world = game_sim::world::World::new(crate::room::dungeon_room());
    assert!(world.spawn_creature(spawn_point(), physique()).is_ok());
}

// --- Spec 0007 R10: the room's walk plays out spec 0004's criteria ---
//
// `scenarios/the-room.json` replayed frame by frame as a capture plays it: the plan holds
// the keys, the player's mapping turns them into a command and that into an intent, and
// the room's world steps once a frame from the second. Each leg is checked against spec
// 0007's table.

/// A leg of the walk: its keys, and where the character is after each of its frames.
struct Leg {
    keys: Vec<String>,
    start: (f64, f64, f64),
    path: Vec<(f64, f64, f64)>,
}

impl Leg {
    fn end(&self) -> (f64, f64, f64) {
        *self.path.last().unwrap_or(&self.start)
    }

    /// The elevations it stood on, in millimetres, in the order first reached.
    fn levels(&self) -> Vec<i64> {
        let mut levels = vec![millimetres(self.start.2)];
        for &(_, _, z) in &self.path {
            if levels.last() != Some(&millimetres(z)) {
                levels.push(millimetres(z));
            }
        }
        levels
    }

    /// How many frames it moved on.
    fn frames_moving(&self) -> usize {
        let mut before = self.start;
        let mut moving = 0;
        for &point in &self.path {
            if distance(point, before) >= 1e-9 {
                moving += 1;
            }
            before = point;
        }
        moving
    }

    /// How many frames at its end it stood still, after arriving where it ended.
    fn frames_stopped(&self) -> usize {
        let end = self.end();
        let still = self.path.iter().rev();
        let still = still
            .take_while(|&&point| distance(point, end) < 1e-9)
            .count();
        if distance(self.start, end) < 1e-9 {
            still
        } else {
            still - 1
        }
    }

    /// How far it moved, start to end, along x and y.
    fn moved(&self) -> (f64, f64) {
        let end = self.end();
        (end.0 - self.start.0, end.1 - self.start.1)
    }
}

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

/// The intent a command sets, as `host` turns one into the other.
///
/// The replay steps the world itself, not through the session: the session shows each tick
/// a frame later, blended, which would shift every leg by a frame. Spec 0004's criteria are
/// about the walk, so they're checked against the world; `host`'s own tests check that the
/// session shows it.
fn intent_of(command: Command) -> Intent {
    match command {
        Command::Move(direction) => Intent::Move(direction),
        Command::Stop => Intent::Stop,
    }
}

/// Plays the room scenario's inputs and returns its legs.
fn replay_the_rooms_walk() -> Vec<Leg> {
    use quantities::spatial::{WorldCoordinate, WorldPosition};
    let inputs = the_rooms_inputs();
    let mut holds = Vec::new();
    let mut first = 1;
    for (keys, frames) in &inputs {
        let last = first + frames - 1;
        let codes: Vec<KeyCode> = keys
            .iter()
            .map(|key| key_named(key).expect("the key is one the spike maps"))
            .collect();
        if !codes.is_empty() {
            holds.push(hold(first, last, &codes));
        }
        first = last + 1;
    }
    let mut plan = CapturePlan::new(CaptureArgs {
        holds,
        ..CaptureArgs::default()
    });
    let mut world = game_sim::world::World::new(crate::room::dungeon_room());
    let me = world
        .spawn_creature(crate::player::spawn_point(), crate::player::physique())
        .expect("the character spawns on the floor");
    let zero = WorldCoordinate::from_metres(0.0).expect("zero is in the world");
    let origin = WorldPosition::new(zero, zero, zero);
    let at = |world: &game_sim::world::World| {
        let offset = origin.displacement_to(world.position_of(me).expect("it exists"));
        (offset.x_metres(), offset.y_metres(), offset.z_metres())
    };
    let mut input = ButtonInput::default();
    let mut frame = 0;
    let mut legs = Vec::new();
    for (keys, frames) in inputs {
        let mut leg = Leg {
            keys,
            start: at(&world),
            path: Vec::new(),
        };
        for _ in 0..frames {
            frame += 1;
            plan.next_frame();
            plan.hold_keys(&mut input);
            // Bevy's first update starts the clock and runs no tick.
            if frame >= 2 {
                world
                    .set_intent(me, intent_of(command_from(&input)))
                    .expect("the character exists");
                world.step();
            }
            leg.path.push(at(&world));
        }
        legs.push(leg);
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

/// Short of a wall's face by no more than a tick's travel and a grid spacing (spec 0004 R7).
fn against(wall: f64, at: f64) -> bool {
    (wall - at).abs() <= 0.05 + 0.25 + 1e-9
}

#[test]
fn the_rooms_walk_stands_until_told_and_opposite_keys_cancel() {
    let legs = replay_the_rooms_walk();
    for leg in [
        &legs[0],
        self::leg(&legs, &["a", "d"], 0),
        &legs[legs.len() - 1],
    ] {
        assert!(
            distance(leg.start, leg.end()) < 1e-9,
            "{:?} moved it from {:?} to {:?}",
            leg.keys,
            leg.start,
            leg.end()
        );
    }
}

#[test]
fn the_rooms_walk_goes_diagonally_and_stops_at_walls_without_sliding() {
    let legs = replay_the_rooms_walk();
    for (keys, wall_x, wall_y) in [(["w", "a"], Some(1.0), None), (["w", "d"], None, Some(7.0))] {
        let leg = leg(&legs, &keys, 0);
        let (dx, dy) = leg.moved();
        // A diagonal moves equally on both axes, at walking speed while it moves.
        assert!(
            (dx.abs() - dy.abs()).abs() < 1e-9,
            "{keys:?} moved ({dx}, {dy})"
        );
        let moving = leg.frames_moving();
        let walked = (dx * dx + dy * dy).sqrt();
        assert!(
            (walked - 0.05 * moving as f64).abs() < 1e-9,
            "{keys:?} walked {walked} m in {moving} ticks"
        );
        // Then a wall stops it dead for at least half a second: it doesn't slide along.
        let end = leg.end();
        assert!(
            wall_x.is_none_or(|x| against(x, end.0)),
            "{keys:?} ended at {end:?}"
        );
        assert!(
            wall_y.is_none_or(|y| against(y, end.1)),
            "{keys:?} ended at {end:?}"
        );
        assert!(
            leg.frames_stopped() >= 15,
            "{keys:?} stood {} frames",
            leg.frames_stopped()
        );
    }
}

#[test]
fn the_rooms_walk_goes_up_and_down_the_bed_and_both_steps() {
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
