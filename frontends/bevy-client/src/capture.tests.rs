//! Spec 0005 R2 (stills) and spec 0007 R2–R4 (one tick a frame, held keys, clip frames).
//! Spec 0007 R10's walk replay is the binary's walk test (spec 0006, 3a.5 R6).
use std::path::PathBuf;

use api::Command;
use bevy::{input::InputPlugin, time::TimeUpdateStrategy};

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

fn north() -> quantities::spatial::Direction {
    quantities::spatial::Direction::from_components(0.0, 1.0, 0.0).expect("north")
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
    // Without --still or --clip the game is played, so it must never quit by itself,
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
/// client's rate.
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

// --- Spec 0007 R3: the client holds the scripted keys on their frames ---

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
fn the_jump_and_run_keys_can_be_held() {
    let read = capture_args(args(&["--hold", "1:8:d,shift,space"]));
    assert_eq!(
        read.map(|read| read.holds),
        Ok(vec![hold(
            1,
            8,
            &[KeyCode::KeyD, KeyCode::ShiftLeft, KeyCode::Space]
        )])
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
    let Command::Move(direction) = crate::keys::command_from(&input, north()) else {
        panic!("holding d didn't move the character");
    };
    assert_eq!((direction.x(), direction.y()), (1.0, 0.0));
}

// --- Spec 0007 R4: the client saves every frame of the clip ---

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
