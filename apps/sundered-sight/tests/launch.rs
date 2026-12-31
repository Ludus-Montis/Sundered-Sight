//! Spec 0006, 3a.5 R7: the binary picks its frontend at launch (`specs/0006-the-split.md`).
//! Spec 0130, 3b.1 R5: it takes the folder to read content from (Decision 0109-1).
//! Spec 0184, 4.1 R11: it takes the space in the dungeon to start in.
//!
//! Written before the implementation. The arguments come as `std::env::args()` gives them,
//! program name first.

use std::path::PathBuf;

use sundered_sight::{FrontendName, Launch};

fn args(words: &[&str]) -> Vec<String> {
    std::iter::once("sundered-sight")
        .chain(words.iter().copied())
        .map(str::to_owned)
        .collect()
}

#[test]
fn without_a_choice_the_frontend_is_bevy() {
    for words in [&[][..], &["--still", "30:room.png"]] {
        let launch = Launch::from_args(args(words)).expect("no choice is a choice of Bevy");
        assert_eq!(launch.frontend, FrontendName::Bevy, "for {words:?}");
        assert_eq!(launch.args, args(words)[1..], "all passed on for {words:?}");
    }
}

#[test]
fn the_frontend_flag_picks_it_and_is_not_passed_on() {
    let rest = ["--still", "30:room.png", "--hold", "1:30:d"];
    for words in [
        &[
            "--frontend",
            "bevy",
            "--still",
            "30:room.png",
            "--hold",
            "1:30:d",
        ][..],
        &[
            "--still",
            "30:room.png",
            "--frontend",
            "bevy",
            "--hold",
            "1:30:d",
        ],
        &[
            "--still",
            "30:room.png",
            "--hold",
            "1:30:d",
            "--frontend",
            "bevy",
        ],
    ] {
        let launch = Launch::from_args(args(words)).expect("bevy is a frontend");
        assert_eq!(launch.frontend, FrontendName::Bevy, "for {words:?}");
        assert_eq!(launch.args, rest, "for {words:?}");
    }
}

#[test]
fn an_unknown_frontend_is_an_error() {
    let error = Launch::from_args(args(&["--frontend", "terminal"]))
        .expect_err("there is no terminal frontend");
    let message = error.to_string();
    assert!(message.contains("terminal"), "{message} names the choice");
    assert!(
        message.contains("bevy"),
        "{message} names the known frontends"
    );
}

#[test]
fn a_missing_or_repeated_frontend_is_an_error() {
    for words in [
        &["--frontend"][..],
        &["--frontend", "bevy", "--frontend", "bevy"],
    ] {
        let read = Launch::from_args(args(words));
        let Err(error) = read else {
            panic!("{words:?} was read as a launch");
        };
        assert!(
            error.to_string().contains("--frontend"),
            "{error} names the flag"
        );
    }
}

#[test]
fn a_content_folder_is_read_from_the_command_line() {
    let rest = ["--still", "30:room.png"];
    for words in [
        &["--content", "my-content", "--still", "30:room.png"][..],
        &["--still", "30:room.png", "--content", "my-content"],
        &[
            "--frontend",
            "bevy",
            "--content",
            "my-content",
            "--still",
            "30:room.png",
        ],
    ] {
        let launch = Launch::from_args(args(words)).expect("a content folder is read");
        assert_eq!(
            launch.content,
            Some(PathBuf::from("my-content")),
            "for {words:?}"
        );
        assert_eq!(launch.frontend, FrontendName::Bevy, "for {words:?}");
        assert_eq!(launch.args, rest, "not passed on, for {words:?}");
    }
    let launch = Launch::from_args(args(&rest)).expect("no folder is fine");
    assert_eq!(launch.content, None, "none given");
}

#[test]
fn a_missing_or_repeated_content_folder_is_an_error() {
    for words in [&["--content"][..], &["--content", "a", "--content", "b"]] {
        let read = Launch::from_args(args(words));
        let Err(error) = read else {
            panic!("{words:?} was read as a launch");
        };
        assert!(
            error.to_string().contains("--content"),
            "{error} names the flag"
        );
    }
}

#[test]
fn a_starting_space_is_read_from_the_command_line() {
    let rest = ["--still", "30:room.png"];
    for words in [
        &["--start", "trench", "--still", "30:room.png"][..],
        &["--still", "30:room.png", "--start", "trench"],
    ] {
        let launch = Launch::from_args(args(words)).expect("a starting space is read");
        assert_eq!(launch.start.as_deref(), Some("trench"), "for {words:?}");
        assert_eq!(launch.args, rest, "not passed on, for {words:?}");
    }
    let launch = Launch::from_args(args(&rest)).expect("no space is fine");
    assert_eq!(launch.start, None, "none given: the content's own start");
}

#[test]
fn a_missing_or_repeated_starting_space_is_an_error() {
    for words in [&["--start"][..], &["--start", "entry", "--start", "exit"]] {
        let read = Launch::from_args(args(words));
        let Err(error) = read else {
            panic!("{words:?} was read as a launch");
        };
        assert!(
            error.to_string().contains("--start"),
            "{error} names the flag"
        );
    }
}
