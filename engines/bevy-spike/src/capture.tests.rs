//! Spec 0005 R2: the spike saves a still at each requested frame, then quits.
use std::path::PathBuf;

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

#[test]
fn no_arguments_capture_nothing() {
    assert_eq!(stills_from_args(args(&[])), Ok(Vec::new()));
}

#[test]
fn stills_are_read_from_the_arguments() {
    let read = stills_from_args(args(&[
        "--still",
        "30:shots/room.png",
        "--still",
        "90:C:/shots/later.png",
    ]));
    assert_eq!(
        read,
        Ok(vec![
            still(30, "shots/room.png"),
            still(90, "C:/shots/later.png")
        ])
    );
}

#[test]
fn a_malformed_still_is_an_error() {
    // Each case, and the word its error must name.
    for (words, named) in [
        (&["--still"][..], "--still"),
        (&["--still", "room.png"], "room.png"),
        (&["--still", "0:room.png"], "0:room.png"),
        (&["--still", "x:room.png"], "x:room.png"),
        (&["--still", "30:"], "30:"),
        (&["--stil", "30:room.png"], "--stil"),
    ] {
        let read = stills_from_args(args(words));
        let Err(error) = read else {
            panic!("{words:?} was read as {read:?}");
        };
        assert!(error.0.contains(named), "{error:?} doesn't name {named}");
    }
}

#[test]
fn a_still_is_due_once_its_frames_have_run() {
    let mut plan = CapturePlan::new(vec![still(2, "b.png"), still(1, "a.png")]);
    assert_eq!(plan.next_frame(), vec![still(1, "a.png")]);
    assert_eq!(plan.next_frame(), vec![still(2, "b.png")]);
    assert_eq!(plan.next_frame(), Vec::new());
}

#[test]
fn the_plan_is_done_when_every_still_is_saved() {
    let mut plan = CapturePlan::new(vec![still(1, "a.png"), still(1, "b.png")]);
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
    // Without --still the spike is played, so it must never quit by itself.
    let mut plan = CapturePlan::new(Vec::new());
    plan.next_frame();
    assert!(!plan.is_done());
}
