//! Spec 0005 R2 (stills) and spec 0007 R2–R4 (one tick a frame, held keys, clip frames).
use std::path::PathBuf;

use api::Command;
use bevy::{input::InputPlugin, time::TimeUpdateStrategy};
use game_sim::intent::Intent;

use super::*;

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

fn still(after_frames: u32, path: &str) -> Still {
    Still {
        after_frames,
        path: PathBuf::from(path),
    }
}

fn hold(first: u32, last: u32, keys: &[KeyCode]) -> Hold {
    Hold {
        first,
        last,
        keys: keys.to_vec(),
    }
}

fn clip(first: u32, last: u32, dir: &str) -> Clip {
    Clip {
        first,
        last,
        dir: PathBuf::from(dir),
    }
}

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

/// Asserts that every case is refused with an error naming its word.
fn each_is_refused(cases: &[(&[&str], &str)]) {
    for &(words, named) in cases {
        let read = capture_args(args(words));
        let Err(error) = read else {
            panic!("{words:?} was read as {read:?}");
        };
        assert!(error.0.contains(named), "{error:?} doesn't name {named}");
    }
}

// --- Spec 0005 R2: stills ---

#[test]
fn no_arguments_capture_nothing() {
    assert_eq!(capture_args(args(&[])), Ok(CaptureArgs::default()));
}

#[test]
fn stills_are_read_from_the_arguments() {
    let read = capture_args(args(&[
        "--still",
        "30:shots/room.png",
        "--still",
        "90:C:/shots/later.png",
    ]));
    assert_eq!(
        read.map(|read| read.stills),
        Ok(vec![
            still(30, "shots/room.png"),
            still(90, "C:/shots/later.png")
        ])
    );
}

#[test]
fn a_malformed_still_is_an_error() {
    each_is_refused(&[
        (&["--still"][..], "--still"),
        (&["--still", "room.png"], "room.png"),
        (&["--still", "0:room.png"], "0:room.png"),
        (&["--still", "x:room.png"], "x:room.png"),
        (&["--still", "30:"], "30:"),
        (&["--stil", "30:room.png"], "--stil"),
    ]);
}

#[test]
fn a_still_is_due_once_its_frames_have_run() {
    let mut plan = CapturePlan::new(CaptureArgs {
        stills: vec![still(2, "b.png"), still(1, "a.png")],
        ..CaptureArgs::default()
    });
    assert_eq!(plan.next_frame(), paths(&["a.png"]));
    assert_eq!(plan.next_frame(), paths(&["b.png"]));
    assert_eq!(plan.next_frame(), paths(&[]));
}

#[test]
fn the_plan_is_done_when_every_still_is_saved() {
    let mut plan = CapturePlan::new(CaptureArgs {
        stills: vec![still(1, "a.png"), still(1, "b.png")],
        ..CaptureArgs::default()
    });
    assert!(!plan.is_done());
    assert_eq!(plan.next_frame().len(), 2);
    assert!(!plan.is_done());
    plan.saved();
    assert!(!plan.is_done());
    plan.saved();
    assert!(plan.is_done());
}

#[test]
fn a_plan_without_stills_is_never_done() {
    // Without --still or --clip the spike is played, so it must never quit by itself,
    // even when it is given keys to hold.
    let mut plan = CapturePlan::new(CaptureArgs {
        holds: vec![hold(1, 2, &[KeyCode::KeyD])],
        ..CaptureArgs::default()
    });
    for _ in 0..3 {
        plan.next_frame();
    }
    assert!(!plan.is_done());
}

// --- Spec 0007 R2: when capturing, each frame runs exactly one tick ---

#[derive(Resource, Default)]
struct TicksRun(u32);

fn count_tick(mut ticks: ResMut<TicksRun>) {
    ticks.0 += 1;
}

/// A headless app with the capture plugin given `words`, counting fixed steps at the
/// spike's rate.
fn app_with(words: &[&str]) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, InputPlugin))
        .add_plugins(CapturePlugin::from_args(args(words)))
        .insert_resource(Time::<Fixed>::from_hz(30.0))
        .init_resource::<TicksRun>()
        .add_systems(FixedUpdate, count_tick);
    app
}

#[test]
fn each_frame_runs_exactly_one_tick_when_capturing() {
    // The still is far off, so the plan never finishes during the test.
    let mut app = app_with(&["--still", "1000:never.png"]);
    // Bevy's first update starts its clock and runs no tick.
    app.update();
    let mut before = app.world().resource::<TicksRun>().0;
    for frame in 2..=60 {
        // However long a frame takes to render, it runs one tick.
        std::thread::sleep(std::time::Duration::from_millis(if frame == 30 {
            120
        } else {
            0
        }));
        app.update();
        let after = app.world().resource::<TicksRun>().0;
        assert_eq!(
            after,
            before + 1,
            "frame {frame} ran {} ticks",
            after - before
        );
        before = after;
    }
}

#[test]
fn the_clock_is_left_alone_when_playing() {
    let app = app_with(&[]);
    assert!(matches!(
        app.world().resource::<TimeUpdateStrategy>(),
        TimeUpdateStrategy::Automatic
    ));
}

// --- Spec 0007 R3: the spike holds the scripted keys on their frames ---

#[test]
fn holds_are_read_from_the_arguments() {
    let read = capture_args(args(&[
        "--hold",
        "31:130:d",
        "--hold",
        "131:150:s,left",
        "--hold",
        "1:1:w,a,up,down,right",
    ]));
    assert_eq!(
        read.map(|read| read.holds),
        Ok(vec![
            hold(31, 130, &[KeyCode::KeyD]),
            hold(131, 150, &[KeyCode::KeyS, KeyCode::ArrowLeft]),
            hold(
                1,
                1,
                &[
                    KeyCode::KeyW,
                    KeyCode::KeyA,
                    KeyCode::ArrowUp,
                    KeyCode::ArrowDown,
                    KeyCode::ArrowRight
                ]
            ),
        ])
    );
}

#[test]
fn a_malformed_hold_is_an_error() {
    each_is_refused(&[
        (&["--hold"][..], "--hold"),
        (&["--hold", "0:3:d"], "0:3:d"),
        (&["--hold", "4:3:d"], "4:3:d"),
        (&["--hold", "x:3:d"], "x:3:d"),
        (&["--hold", "1:3:q"], "q"),
        (&["--hold", "1:3:"], "1:3:"),
        (&["--hold", "1:d"], "1:d"),
    ]);
}

/// The plan's next frame, with its keys held: which of `keys` are pressed.
fn pressed_next_frame(
    plan: &mut CapturePlan,
    input: &mut ButtonInput<KeyCode>,
    keys: &[KeyCode],
) -> Vec<KeyCode> {
    plan.next_frame();
    plan.hold_keys(input);
    keys.iter()
        .copied()
        .filter(|&key| input.pressed(key))
        .collect()
}

#[test]
fn keys_are_held_on_their_frames_only() {
    let (d, w) = (KeyCode::KeyD, KeyCode::KeyW);
    let mut plan = CapturePlan::new(CaptureArgs {
        holds: vec![hold(2, 3, &[d]), hold(3, 4, &[w])],
        ..CaptureArgs::default()
    });
    let mut input = ButtonInput::default();
    let expected: [&[KeyCode]; 5] = [&[], &[d], &[d, w], &[w], &[]];
    for (frame, keys) in (1..).zip(expected) {
        assert_eq!(
            pressed_next_frame(&mut plan, &mut input, &[d, w]),
            keys,
            "frame {frame}"
        );
    }
}

#[test]
fn a_held_key_steers_like_a_pressed_one() {
    let mut plan = CapturePlan::new(CaptureArgs {
        holds: vec![hold(1, 1, &[KeyCode::KeyD])],
        ..CaptureArgs::default()
    });
    let mut input = ButtonInput::default();
    plan.next_frame();
    plan.hold_keys(&mut input);
    let Command::Move(direction) = crate::player::command_from(&input) else {
        panic!("holding d didn't move the character");
    };
    assert_eq!((direction.x(), direction.y()), (1.0, 0.0));
}

// --- Spec 0007 R4: the spike saves every frame of the clip ---

#[test]
fn a_clip_is_read_from_the_arguments() {
    let read = capture_args(args(&["--clip", "1:300:C:/shots/pr7-the-room-clip"]));
    assert_eq!(
        read.map(|read| read.clip),
        Ok(Some(clip(1, 300, "C:/shots/pr7-the-room-clip")))
    );
}

#[test]
fn a_malformed_or_repeated_clip_is_an_error() {
    each_is_refused(&[
        (&["--clip"][..], "--clip"),
        (&["--clip", "0:3:frames"], "0:3:frames"),
        (&["--clip", "4:3:frames"], "4:3:frames"),
        (&["--clip", "x:3:frames"], "x:3:frames"),
        (&["--clip", "1:3:"], "1:3:"),
        (&["--clip", "1:frames"], "1:frames"),
        (&["--clip", "1:3:a", "--clip", "4:5:b"], "--clip"),
    ]);
}

#[test]
fn each_clip_frame_is_due_on_its_frame() {
    let mut plan = CapturePlan::new(CaptureArgs {
        stills: vec![still(3, "s.png")],
        clip: Some(clip(2, 4, "c")),
        ..CaptureArgs::default()
    });
    assert_eq!(plan.next_frame(), paths(&[]));
    assert_eq!(plan.next_frame(), paths(&["c/frame000000.png"]));
    assert_eq!(plan.next_frame(), paths(&["s.png", "c/frame000001.png"]));
    assert_eq!(plan.next_frame(), paths(&["c/frame000002.png"]));
    assert_eq!(plan.next_frame(), paths(&[]));
}

#[test]
fn the_plan_waits_for_every_clip_frame() {
    let mut plan = CapturePlan::new(CaptureArgs {
        stills: vec![still(1, "s.png")],
        clip: Some(clip(1, 2, "c")),
        ..CaptureArgs::default()
    });
    assert_eq!(plan.next_frame().len(), 2);
    assert_eq!(plan.next_frame().len(), 1);
    plan.saved();
    plan.saved();
    assert!(!plan.is_done());
    plan.saved();
    assert!(plan.is_done());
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
// THROWAWAY until 3a.5: the replay moves to `game` with the world it builds.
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
    let mut world = game_sim::world::World::new(crate::terrain_view::dungeon_room().terrain);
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
                    .set_intent(me, intent_of(crate::player::command_from(&input)))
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
